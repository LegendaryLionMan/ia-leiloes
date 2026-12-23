use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::Command,
};

fn validate_windows_exe(path: &Path) -> Result<()> {
    let mut file = File::open(path).with_context(|| format!("Opening {}", path.display()))?;
    let mut magic = [0; 2];
    file.read_exact(&mut magic)?;
    ensure!(magic == *b"MZ", "Executável Windows inválido.");
    file.seek(SeekFrom::Start(0x3c))?;
    let mut offset = [0; 4];
    file.read_exact(&mut offset)?;
    file.seek(SeekFrom::Start(u32::from_le_bytes(offset).into()))?;
    let mut header = [0; 6];
    file.read_exact(&mut header)?;
    ensure!(
        header == *b"PE\x00\x00\x64\x86",
        "Esperava um executável Windows x64."
    );
    Ok(())
}

fn validate_archive(path: &Path, prefix: &str) -> Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(path)?)?;
    let mut files = BTreeSet::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name()?.into_owned();
        let lower = name.to_ascii_lowercase();
        ensure!(
            name.starts_with(prefix)
                && file.enclosed_name().is_some()
                && !name.contains('\\')
                && !name.split('/').any(|part| part == "..")
                && ![".py", ".pyw", ".pyi", ".pyc", ".pyo", "/pyproject.toml"]
                    .iter()
                    .any(|suffix| lower.ends_with(suffix))
                && !name.contains("/.tmp/")
                && !name.contains("/target/")
                && ![".db", ".db-shm", ".db-wal", ".sqlite", ".sqlite3", ".env"]
                    .iter()
                    .any(|suffix| lower.ends_with(suffix))
                && !lower
                    .split('/')
                    .any(|p| p.starts_with(".env.") || p == "credentials.json")
                && ![
                    ".pem",
                    ".key",
                    ".sqlite-wal",
                    ".sqlite3-wal",
                    ".sqlite-shm",
                    ".sqlite3-shm"
                ]
                .iter()
                .any(|suffix| lower.ends_with(suffix)),
            "Conteúdo do ZIP inválido: {name}"
        );
        // Reading each entry through ZipArchive checks its CRC.
        io::copy(&mut file, &mut io::sink())?;
        files.insert(name);
    }
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "src/main.rs",
        "web/painel.rs",
        "web/wasm.rs",
    ] {
        ensure!(
            files.contains(&format!("{prefix}src/rust/{file}")),
            "Falta o código Rust no ZIP."
        );
    }
    Ok(())
}

fn validate_demo(document: &str) -> Result<()> {
    ensure!(
        !document.contains("LO000-PRIVADO"),
        "Conteúdo de teste privado na demonstração"
    );
    let package = document
        .split_once("id=\"pacote\">")
        .context("Falta o pacote da demonstração")?
        .1
        .split_once("</script>")
        .context("Pacote da demonstração incompleto")?
        .0;
    let package: Value = serde_json::from_str(package)?;
    let demo = &package["dados"];
    let lots = demo["lotes"]
        .as_array()
        .context("Faltam anúncios da demonstração")?;
    let references: BTreeSet<_> = lots
        .iter()
        .filter_map(|lot| lot["referencia"].as_str().map(str::to_owned))
        .collect();
    let expected: BTreeSet<_> = (1..=36).map(|n| format!("DEMO-{n:02}")).collect();
    ensure!(
        demo["demonstracao"] == true && lots.len() == 36 && references == expected,
        "A demonstração tem conteúdo inesperado."
    );
    Ok(())
}

fn sha256_line(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 32 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    let hash = ia_leiloes::hexadecimal(&digest.finalize());
    let name = path
        .file_name()
        .context("Nome de ficheiro inválido")?
        .to_string_lossy();
    Ok(format!("{hash}  {name}\n"))
}

fn execute(command: &mut Command) -> Result<()> {
    let status = command.status()?;
    ensure!(status.success(), "Command failed: {command:?}");
    Ok(())
}

pub(super) fn pack(
    root: &Path,
    tag: &str,
    rust_bin: Option<PathBuf>,
    windows_exe: Option<PathBuf>,
) -> Result<()> {
    let binaries = root.join("src/rust/target/release");
    let name = if cfg!(windows) {
        "ia-leiloes.exe"
    } else {
        "ia-leiloes"
    };
    let rust_bin = rust_bin
        .unwrap_or_else(|| binaries.join(name))
        .canonicalize()?;
    let windows_exe = windows_exe
        .unwrap_or_else(|| binaries.join("ia-leiloes.exe"))
        .canonicalize()?;
    let version = Command::new(&rust_bin)
        .arg("--version")
        .current_dir(root)
        .output()?;
    ensure!(
        version.status.success()
            && String::from_utf8(version.stdout)?.split_whitespace().last()
                == tag.strip_prefix('v'),
        "Versão do executável incompatível com a etiqueta."
    );
    validate_windows_exe(&windows_exe)?;

    let output = root.join("dist");
    fs::create_dir_all(&output)?;
    let name = format!("ia-leiloes-{tag}");
    let source = output.join(format!("{name}.zip"));
    let html = output.join(format!("{name}.html"));
    let exe = output.join(format!("{name}-windows-x64.exe"));
    execute(
        Command::new("git")
            .current_dir(root)
            .args([
                "archive",
                "--format=zip",
                &format!("--prefix={name}/"),
                "-o",
            ])
            .arg(&source)
            .arg("HEAD"),
    )?;
    validate_archive(&source, &format!("{name}/"))?;
    execute(
        Command::new(&rust_bin)
            .current_dir(root)
            .args(["build", "--out"])
            .arg(&html),
    )?;
    validate_demo(&fs::read_to_string(&html)?)?;
    fs::copy(&windows_exe, &exe)?;

    let sums = [source, html, exe]
        .iter()
        .map(|p| sha256_line(p))
        .collect::<Result<Vec<_>>>()?
        .concat();
    fs::write(output.join("SHA256SUMS.txt"), &sums)?;
    let notes = format!(
        "## IA Leilões {tag}\n\n\
        Explore imóveis por distrito e concelho, compare o valor por metro quadrado com a mediana do INE e consulte as condições de cada venda.\n\n\
        - **{name}.html** - demonstração autónoma com 36 anúncios fictícios. Abra o ficheiro no navegador.\n\
        - **{name}-windows-x64.exe** - executável autónomo para Windows x64. No PowerShell, execute `.\\{name}-windows-x64.exe recolher` e `.\\{name}-windows-x64.exe servir`.\n\
        - **{name}.zip** - código-fonte da aplicação e das ferramentas em Rust. O ZIP inclui também a interface HTML, CSS e JavaScript. Extraia o ZIP. Instale o Rust estável e o destino `wasm32-unknown-unknown` com `rustup target add wasm32-unknown-unknown`; compile com `cargo build --locked --release --manifest-path src/rust/Cargo.toml --bin ia-leiloes`.\n\
        - **SHA256SUMS.txt** - somas de verificação dos três ficheiros.\n\n\
        [Demonstração no navegador](https://legendarylionman.github.io/ia-leiloes/) · [Histórico](https://github.com/LegendaryLionMan/ia-leiloes/blob/{tag}/CHANGELOG.md)\n"
    );
    fs::write(output.join("notas.md"), notes)?;
    print!("{sums}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_demo_references_and_flag() {
        let lots: Vec<_> = (1..=36)
            .map(|n| serde_json::json!({"referencia": format!("DEMO-{n:02}")}))
            .collect();
        let mut package = serde_json::json!({"dados": {"lotes": lots, "demonstracao": true}});
        let document = |value: &Value| format!("<script id=\"pacote\">{value}</script>");
        validate_demo(&document(&package)).unwrap();
        package["dados"]["lotes"][0]["referencia"] = "pessoal".into();
        assert!(validate_demo(&document(&package)).is_err());
    }

    #[test]
    fn rejects_wrong_windows_machine() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        let mut pe = vec![0; 0x86];
        pe[..2].copy_from_slice(b"MZ");
        pe[0x3c] = 0x80;
        pe[0x80..].copy_from_slice(b"PE\x00\x00\x64\x86");
        fs::write(temp.path(), &pe).unwrap();
        validate_windows_exe(temp.path()).unwrap();
        pe[0x84] = 0x4c;
        fs::write(temp.path(), &pe).unwrap();
        assert!(validate_windows_exe(temp.path()).is_err());
    }

    #[test]
    fn checksum_preserves_the_sha256sum_format_across_read_boundaries() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("exemplo.zip");
        fs::write(&file, vec![0u8; 65537]).unwrap();
        assert_eq!(
            sha256_line(&file).unwrap(),
            "3266304f31be278d06c3bd3eb9aa3e00c59bedec0a890de466568b0b90b0e01f  exemplo.zip\n"
        );
    }

    #[test]
    fn validates_source_archive_layout() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        for extra in [
            "project/README.md",
            "project/.tmp/private.db",
            "project/../outside",
            "project/run.PY",
            "project/tools/pyproject.toml",
            "project/catalogo.SQLITE3",
            "project/.env.local",
            "project/key.pem",
        ] {
            let mut writer = zip::ZipWriter::new(File::create(temp.path()).unwrap());
            for name in [
                "project/src/rust/Cargo.toml",
                "project/src/rust/Cargo.lock",
                "project/src/rust/src/main.rs",
                "project/src/rust/web/painel.rs",
                "project/src/rust/web/wasm.rs",
                extra,
            ] {
                writer
                    .start_file(name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                std::io::Write::write_all(&mut writer, b"content").unwrap();
            }
            writer.finish().unwrap();
            assert_eq!(
                validate_archive(temp.path(), "project/").is_ok(),
                extra.ends_with("README.md")
            );
        }
    }
}
