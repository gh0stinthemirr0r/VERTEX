//! Authenticated encryption, with a fresh nonce for every message.

use crate::{Result, VaultError};
use aws_lc_rs::aead::{AES_256_GCM_SIV, Aad, Nonce, RandomizedNonceKey};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

#[derive(Clone)]
pub struct Key(Zeroizing<[u8; 32]>);

/// Ciphertext as it stands in the file.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Sealed {
    nonce: String,
    data: String,
}

pub fn random<const N: usize>() -> Result<[u8; N]> {
    let mut out = [0u8; N];
    aws_lc_rs::rand::fill(&mut out).map_err(|_| VaultError::System("no random numbers".into()))?;
    Ok(out)
}

/// Says what a ciphertext is for. A wrong purpose fails like a wrong key.
fn bound(purpose: &str) -> Aad<Vec<u8>> {
    Aad::from(format!("vertex-vault/1/{purpose}").into_bytes())
}

impl Key {
    pub fn random() -> Result<Self> {
        random().map(|b| Self(Zeroizing::new(b)))
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(|b| Self(Zeroizing::new(b)))
    }

    pub fn bytes(&self) -> &[u8] {
        &*self.0
    }

    pub fn seal(&self, secret: &[u8], purpose: &str) -> Result<Sealed> {
        let failed = |_| VaultError::System("encryption failed".into());
        let cipher = RandomizedNonceKey::new(&AES_256_GCM_SIV, self.bytes()).map_err(failed)?;
        let mut data = secret.to_vec();
        let nonce = cipher.seal_in_place_append_tag(bound(purpose), &mut data).map_err(failed)?;
        Ok(Sealed { nonce: hex::encode(nonce.as_ref()), data: hex::encode(data) })
    }

    /// `None` when the key, the purpose or the data is not the original one.
    pub fn open(&self, sealed: &Sealed, purpose: &str) -> Option<Zeroizing<Vec<u8>>> {
        let cipher = RandomizedNonceKey::new(&AES_256_GCM_SIV, self.bytes()).ok()?;
        let nonce = Nonce::try_assume_unique_for_key(&hex::decode(&sealed.nonce).ok()?).ok()?;
        let mut data = Zeroizing::new(hex::decode(&sealed.data).ok()?);
        let length = cipher.open_in_place(nonce, bound(purpose), &mut data).ok()?.len();
        data.truncate(length);
        Some(data)
    }
}
