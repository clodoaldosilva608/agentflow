//! Armazenamento local cifrado de segredos (chaves de API, tokens).
//!
//! Por que existe: no Android, o backend do crate `keyring` não tem
//! persistência confiável — `set_password` pode parecer funcionar e
//! `get_password` retornar `None`, fazendo o perfil ficar "sem chave".
//! Este módulo guarda cada segredo em arquivo privado do aplicativo
//! (sandbox do Android / diretório de dados no desktop), cifrado com
//! ChaCha20-Poly1305 (criptografia autenticada) e uma chave local
//! aleatória de 32 bytes em arquivo separado. Arquivos e diretório são
//! criados com permissão restrita (0600/0700) onde o SO permite.
//!
//! Honestidade: isto NÃO é o cofre do sistema operacional nem o
//! Android Keystore — a chave local fica no mesmo sandbox privado do
//! app. A cifra protege contra leitura casual/cópia do arquivo isolado
//! e o sandbox protege contra outros aplicativos; quem tiver acesso
//! root ao aparelho desbloqueado pode extrair os segredos. No desktop,
//! a casca tenta primeiro o cofre do SO (com leitura de volta) e só
//! usa este armazenamento como reserva verificada.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand_core::{OsRng, RngCore};

#[derive(Debug, thiserror::Error)]
pub enum SecretStoreError {
    #[error("falha de E/S no armazenamento de segredos: {0}")]
    Io(#[from] std::io::Error),
    #[error("segredo corrompido ou chave local inválida")]
    Corrupt,
    #[error("nome de segredo inválido")]
    InvalidName,
}

const KEY_FILE: &str = ".master-key";
const NONCE_LEN: usize = 12;

/// Sanitiza o nome do segredo para uso como nome de arquivo: mantém
/// `[A-Za-z0-9._-]`, troca o resto por `_` e rejeita vazio/`.`/`..`.
#[must_use]
pub fn sanitize_user(user: &str) -> Option<String> {
    let cleaned: String = user
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." || cleaned.starts_with('.') {
        None
    } else {
        Some(cleaned)
    }
}

fn restrict(path: &Path, dir: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if dir { 0o700 } else { 0o600 };
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    {
        let _ = (path, dir);
    }
}

/// Cofre em arquivos cifrados dentro de um diretório privado do app.
#[derive(Debug, Clone)]
pub struct FileSecretStore {
    dir: PathBuf,
}

impl FileSecretStore {
    #[must_use]
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn ensure_dir(&self) -> Result<(), SecretStoreError> {
        fs::create_dir_all(&self.dir)?;
        restrict(&self.dir, true);
        Ok(())
    }

    fn master_key(&self) -> Result<[u8; 32], SecretStoreError> {
        self.ensure_dir()?;
        let path = self.dir.join(KEY_FILE);
        if let Ok(bytes) = fs::read(&path) {
            return bytes.try_into().map_err(|_| SecretStoreError::Corrupt);
        }
        let mut key = [0u8; 32];
        OsRng.fill_bytes(&mut key);
        let mut file = fs::File::create(&path)?;
        file.write_all(&key)?;
        file.sync_all()?;
        restrict(&path, false);
        Ok(key)
    }

    fn secret_path(&self, user: &str) -> Result<PathBuf, SecretStoreError> {
        let name = sanitize_user(user).ok_or(SecretStoreError::InvalidName)?;
        Ok(self.dir.join(format!("{name}.secret")))
    }

    /// Guarda o segredo cifrado e verifica com leitura de volta.
    ///
    /// # Errors
    /// Nome inválido, falha de E/S ou leitura de volta divergente.
    pub fn set_secret(&self, user: &str, value: &str) -> Result<(), SecretStoreError> {
        let path = self.secret_path(user)?;
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.master_key()?));
        let mut nonce = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce);
        let ciphertext = cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: value.as_bytes(),
                    aad: user.as_bytes(),
                },
            )
            .map_err(|_| SecretStoreError::Corrupt)?;
        let mut blob = nonce.to_vec();
        blob.extend_from_slice(&ciphertext);
        let tmp = path.with_extension("secret.tmp");
        {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&blob)?;
            file.sync_all()?;
        }
        restrict(&tmp, false);
        fs::rename(&tmp, &path)?;
        restrict(&path, false);
        // Leitura de volta: só declara sucesso se reler igual.
        match self.get_secret(user)? {
            Some(read_back) if read_back == value => Ok(()),
            _ => Err(SecretStoreError::Corrupt),
        }
    }

    /// Lê e decifra o segredo; `None` se não existir.
    ///
    /// # Errors
    /// Nome inválido, falha de E/S ou arquivo corrompido/adulterado.
    pub fn get_secret(&self, user: &str) -> Result<Option<String>, SecretStoreError> {
        let path = self.secret_path(user)?;
        let blob = match fs::read(&path) {
            Ok(blob) => blob,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if blob.len() <= NONCE_LEN {
            return Err(SecretStoreError::Corrupt);
        }
        let (nonce, ciphertext) = blob.split_at(NONCE_LEN);
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.master_key()?));
        let plain = cipher
            .decrypt(
                Nonce::from_slice(nonce),
                Payload {
                    msg: ciphertext,
                    aad: user.as_bytes(),
                },
            )
            .map_err(|_| SecretStoreError::Corrupt)?;
        String::from_utf8(plain)
            .map(Some)
            .map_err(|_| SecretStoreError::Corrupt)
    }

    /// Apaga o segredo; ausência não é erro.
    ///
    /// # Errors
    /// Nome inválido ou falha de E/S ao remover.
    pub fn delete_secret(&self, user: &str) -> Result<(), SecretStoreError> {
        let path = self.secret_path(user)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(tag: &str) -> (PathBuf, FileSecretStore) {
        let dir = std::env::temp_dir().join(format!(
            "agentflow-secret-store-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        (dir.clone(), FileSecretStore::new(dir))
    }

    #[test]
    fn set_get_delete_roundtrip() {
        let (dir, store) = temp_store("roundtrip");
        assert_eq!(store.get_secret("ai-provider-key-1").unwrap(), None);
        store
            .set_secret("ai-provider-key-1", "chave-ficticia-123")
            .unwrap();
        assert_eq!(
            store.get_secret("ai-provider-key-1").unwrap().as_deref(),
            Some("chave-ficticia-123")
        );
        // Sobrescrever e reler (read-back interno já verifica).
        store
            .set_secret("ai-provider-key-1", "outra-ficticia")
            .unwrap();
        assert_eq!(
            store.get_secret("ai-provider-key-1").unwrap().as_deref(),
            Some("outra-ficticia")
        );
        store.delete_secret("ai-provider-key-1").unwrap();
        assert_eq!(store.get_secret("ai-provider-key-1").unwrap(), None);
        store.delete_secret("ai-provider-key-1").unwrap();
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn file_does_not_contain_plaintext() {
        let (dir, store) = temp_store("cipher");
        store
            .set_secret("home-assistant-token", "token-ficticio-secreto")
            .unwrap();
        let blob = fs::read(dir.join("home-assistant-token.secret")).unwrap();
        assert!(!blob
            .windows(8)
            .any(|window| window == b"ficticio" || window == b"secreto-"));
        // Outro nome (AAD diferente) não decifra o mesmo arquivo.
        fs::copy(
            dir.join("home-assistant-token.secret"),
            dir.join("outro.secret"),
        )
        .unwrap();
        assert!(store.get_secret("outro").is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn sanitize_user_blocks_traversal() {
        assert_eq!(
            sanitize_user("ai-provider-key-abc_1").as_deref(),
            Some("ai-provider-key-abc_1")
        );
        assert_eq!(sanitize_user("../etc/passwd"), None);
        assert_eq!(sanitize_user(".."), None);
        assert_eq!(sanitize_user(""), None);
        assert_eq!(sanitize_user(".master-key"), None);
        let (dir, store) = temp_store("sanitize");
        store.set_secret("a/b", "x-ficticio").unwrap();
        assert_eq!(
            store.get_secret("a/b").unwrap().as_deref(),
            Some("x-ficticio")
        );
        assert!(dir.join("a_b.secret").exists());
        let _ = fs::remove_dir_all(dir);
    }
}
