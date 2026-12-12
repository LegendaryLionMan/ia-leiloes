"""Detetar segredos, chaves privadas e caminhos pessoais sem imprimir os valores."""

from __future__ import annotations

import argparse
import re
import subprocess
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

SKIP_DIRS = {
    ".git",
    "__pycache__",
    ".pytest_cache",
    ".venv",
    "venv",
    "dist",
    "build",
    "qa_screenshots",
    "node_modules",
    ".meta",
    ".tmp",
}
SKIP_EXTENSIONS = {
    ".png",
    ".jpg",
    ".jpeg",
    ".webp",
    ".gif",
    ".ico",
    ".bmp",
    ".mp3",
    ".wav",
    ".flac",
    ".mp4",
    ".mov",
    ".webm",
    ".db",
    ".db-wal",
    ".db-shm",
    ".pyc",
    ".woff",
    ".woff2",
}

ALLOWED_PLACEHOLDER_USERS = {
    "<user>",
    "<username>",
    "user",
    "username",
    "yourname",
    "your-user",
    "alice",
    "bob",
    "runner",
    "vscode",
    "codespace",
    "developer",
    "...",
}

SECRET_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    (
        "api_key_or_token",
        re.compile(
            r"\b(?:sk-[A-Za-z0-9_-]{20,}|sk-or-[A-Za-z0-9_-]{20,}|sk-proj-[A-Za-z0-9_-]{20,}|"
            r"ghp_[A-Za-z0-9_]{20,}|gho_[A-Za-z0-9_]{20,}|ghu_[A-Za-z0-9_]{20,}|"
            r"ghs_[A-Za-z0-9_]{20,}|ghr_[A-Za-z0-9_]{20,}|github_pat_[A-Za-z0-9_]{20,}|"
            r"AIzaSy[A-Za-z0-9_-]{20,}|xai-[A-Za-z0-9_-]{20,}|"
            r"AKIA[A-Z0-9]{16}|ASIA[A-Z0-9]{16})\b"
        ),
    ),
    (
        "private_key_block",
        re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH |DSA |PGP )?PRIVATE KEY-----"),
    ),
    (
        "credentialed_db_uri",
        re.compile(r"(?:postgres|postgresql|mongodb|redis|mysql)://[^\"'\s]+:[^@\s]+@"),
    ),
]

USER_PATH_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    (
        "hardcoded_windows_user_path",
        re.compile(r"[A-Za-z]:\\Users\\([^\\\s\"'`<>)\]]+)", re.IGNORECASE),
    ),
    (
        "hardcoded_macos_user_path",
        re.compile(r"(?<![A-Za-z0-9_])/Users/([^/\s\"'`<>)\]]+)"),
    ),
    (
        "hardcoded_linux_user_path",
        re.compile(r"(?<![A-Za-z0-9_])/home/([^/\s\"'`<>)\]]+)"),
    ),
]


def _candidate_files(root: Path) -> list[Path]:
    """Usar o índice de Git ou percorrer pastas numa cópia sem histórico."""
    git_dir = root / ".git"
    if git_dir.exists():
        try:
            proc = subprocess.run(
                [
                    "git",
                    "-C",
                    str(root),
                    "ls-files",
                    "-z",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                ],
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=15,
                check=True,
            )
            files = [root / line for line in proc.stdout.split("\0") if line.strip()]
            if files:
                return files
        except Exception:
            pass
    return [p for p in root.rglob("*") if p.is_file()]


def scan_repo(root: Path = REPO_ROOT) -> list[dict[str, object]]:
    """Devolver apenas o ficheiro, a linha e a regra que originou a ocorrência."""
    root = Path(root).resolve()
    findings: list[dict[str, object]] = []
    self_path = Path(__file__).resolve()

    for path in _candidate_files(root):
        if not path.is_file():
            continue
        try:
            rel = path.resolve().relative_to(root)
        except ValueError:
            continue
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if path.suffix.lower() in SKIP_EXTENSIONS:
            continue
        if path.resolve() == self_path or rel.as_posix() == "tools/security_audit.py":
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue

        for lineno, line in enumerate(text.splitlines(), start=1):
            for rule, pat in SECRET_PATTERNS:
                match = pat.search(line)
                if match:
                    findings.append(
                        {
                            "file": rel.as_posix(),
                            "line": lineno,
                            "rule": rule,
                        }
                    )
            for rule, pat in USER_PATH_PATTERNS:
                for match in pat.finditer(line):
                    user_seg = match.group(1).strip().strip(".,;:")
                    if (
                        user_seg.lower() in ALLOWED_PLACEHOLDER_USERS
                        or user_seg.startswith("<")
                    ):
                        continue
                    findings.append(
                        {
                            "file": rel.as_posix(),
                            "line": lineno,
                            "rule": rule,
                        }
                    )
    return findings


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=REPO_ROOT)
    args = parser.parse_args(argv)

    findings = scan_repo(args.root)
    if findings:
        print(f"Auditoria reprovada · {len(findings)} ocorrências")
        for f in findings:
            print(f"  [{f['rule']}] {f['file']}:{f['line']}")
        return 1

    print(
        "Auditoria aprovada · Sem segredos, chaves privadas ou caminhos pessoais detetados."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
