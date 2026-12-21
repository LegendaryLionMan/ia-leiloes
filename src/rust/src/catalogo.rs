use crate::analise::comparar;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, MAIN_DB, OpenFlags, OptionalExtension, params};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;
use time::{OffsetDateTime, format_description::well_known::Rfc3339, macros::format_description};

const MEDIANAS: &[u8] = include_bytes!("../../../dados/medianas.json");

#[derive(Clone)]
pub struct Catalogo {
    pub base: PathBuf,
    pub medianas: Option<PathBuf>,
}

pub fn ler_serie(caminho: Option<&Path>) -> Result<Value> {
    let serie: Value = match caminho {
        Some(p) => serde_json::from_slice(
            &fs::read(p).with_context(|| format!("Leitura de {}", p.display()))?,
        )?,
        None => serde_json::from_slice(MEDIANAS)?,
    };
    ensure!(
        serie["zonas"].is_object() && serie["periodo"].is_string(),
        "Série municipal inválida."
    );
    if let Some(codigo) = serie.get("indicador") {
        ensure!(codigo == "0012241", "Indicador do INE inesperado.");
    }
    Ok(serie)
}

fn abrir_leitura(base: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(
        base,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?)
}

fn tabela(db: &Connection, nome: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
        [nome],
        |r| r.get(0),
    )?)
}

fn ler_lotes(dados: &str) -> Result<Vec<Value>> {
    let lotes: Vec<Value> = serde_json::from_str(dados)?;
    ensure!(
        lotes.iter().all(|l| l["referencia"].is_string()),
        "Referência em falta no catálogo."
    );
    Ok(lotes)
}

impl Catalogo {
    pub fn painel(&self) -> Result<Value> {
        let vazio = || json!({"atualizado": null, "lotes": []});
        if !self.base.try_exists()? {
            return Ok(vazio());
        }
        let mut db = abrir_leitura(&self.base)?;
        // Uma única fotografia da base, mesmo durante uma recolha.
        let tx = db.transaction()?;
        if !tabela(&tx, "recolhas")? {
            return Ok(vazio());
        }
        let ultima = tx
            .query_row(
                "SELECT instante,dados FROM recolhas ORDER BY id DESC LIMIT 1",
                [],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()?;
        let Some((instante, dados)) = ultima else {
            return Ok(vazio());
        };
        let mut lotes = ler_lotes(&dados)?;
        let mut detalhes = HashMap::new();
        if tabela(&tx, "detalhes")? {
            let limite = OffsetDateTime::parse(&instante, &Rfc3339)?.unix_timestamp() - 86400;
            let mut consulta = tx.prepare("SELECT ref,dados FROM detalhes WHERE instante > ?1")?;
            for linha in consulta.query_map([limite], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })? {
                let (referencia, resumo) = linha?;
                detalhes.insert(referencia, resumo);
            }
        }
        let anterior = tx
            .query_row(
                "SELECT instante,dados FROM recolhas WHERE instante < ?1 ORDER BY id DESC LIMIT 1",
                [&instante],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()?;
        tx.commit()?;
        let mut historico = HashMap::new();
        if let Some((data, dados)) = anterior {
            for lote in ler_lotes(&dados)? {
                historico.insert(lote["referencia"].as_str().unwrap().to_owned(), json!({
                    "valorMinimo": lote["valorMinimo"], "lanceAtual": lote["lanceAtual"], "instante": data
                }));
            }
        }
        let serie = ler_serie(self.medianas.as_deref())?;
        for lote in &mut lotes {
            let referencia = lote["referencia"].as_str().unwrap();
            let anterior = historico.remove(referencia);
            if let Some(dados) = detalhes.remove(referencia) {
                let campos: serde_json::Map<String, Value> = serde_json::from_str(&dados)?;
                lote.as_object_mut().unwrap().extend(campos);
            }
            lote["mercado"] = comparar(lote, &serie);
            if let Some(valor) = anterior {
                lote["anterior"] = valor;
            }
        }
        Ok(json!({"atualizado": instante, "lotes": lotes}))
    }
}

pub fn com_sufixo(base: &Path, sufixo: &str) -> PathBuf {
    let mut nome = base.as_os_str().to_owned();
    nome.push(sufixo);
    nome.into()
}

pub fn reservar(base: &Path) -> Result<File> {
    fs::create_dir_all(base.parent().context("Caminho da base inválido.")?)?;
    let reserva = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(com_sufixo(base, ".lock"))?;
    reserva
        .try_lock()
        .context("Já existe uma recolha em curso.")?;
    Ok(reserva)
}

fn salvaguardar(base: &Path) -> Result<()> {
    if !base.try_exists()? || base.metadata()?.len() == 0 {
        return Ok(());
    }
    let db = abrir_leitura(base)?;
    ensure!(
        tabela(&db, "recolhas")?,
        "Base desconhecida. Escolha um catálogo do IA Leilões."
    );
    let destino = com_sufixo(base, ".antes-rust.db");
    if destino.try_exists()? {
        let copia = abrir_leitura(&destino)?;
        ensure!(tabela(&copia, "recolhas")?, "Cópia de segurança inválida.");
        return Ok(());
    }
    let tmp = NamedTempFile::new_in(base.parent().unwrap())?;
    db.backup(MAIN_DB, tmp.path(), None::<fn(rusqlite::backup::Progress)>)?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(&destino)?;
    println!("Cópia de segurança: {}", destino.display());
    Ok(())
}

pub fn guardar(base: &Path, lotes: &[Value]) -> Result<()> {
    salvaguardar(base)?;
    let mut db = Connection::open(base)?;
    let tx = db.transaction()?;
    tx.execute(
        "CREATE TABLE IF NOT EXISTS recolhas (id INTEGER PRIMARY KEY, instante TEXT, dados TEXT)",
        [],
    )?;
    tx.execute(
        "INSERT INTO recolhas(instante,dados) VALUES (?1,?2)",
        params![
            OffsetDateTime::now_utc().format(format_description!(
                "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6]+00:00"
            ))?,
            serde_json::to_string(lotes)?
        ],
    )?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_consistente_e_recuperacao() -> Result<()> {
        let pasta = tempfile::tempdir()?;
        let base = pasta.path().join("catálogo.db");
        let _reserva = reservar(&base)?;
        assert!(reservar(&base).is_err());
        guardar(&base, &[json!({"referencia":"A"})])?;
        let db = Connection::open(&base)?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL; UPDATE recolhas SET dados='[{\"referencia\":\"B\"}]'",
        )?;
        guardar(&base, &[json!({"referencia":"C"})])?;
        let copia = com_sufixo(&base, ".antes-rust.db");
        let original = Catalogo {
            base: copia,
            medianas: None,
        };
        assert_eq!(original.painel()?["lotes"][0]["referencia"], "B");
        db.execute_batch("BEGIN IMMEDIATE; DELETE FROM recolhas;")?;
        drop(db);
        assert_eq!(
            Catalogo {
                base,
                medianas: None
            }
            .painel()?["lotes"][0]["referencia"],
            "C"
        );
        Ok(())
    }
}
