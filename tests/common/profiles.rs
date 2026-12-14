// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Writes profiles and credentials files, as the `ant` CLI does.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anthropic::credentials::profiles::{
    ConfigDir, IdentityTokenSource, OidcFederation, ProfileConfig, UserOAuth,
};
use serde_json::{Map, Value};

/// The contents of a credentials file.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl Tokens {
    pub fn new(access_token: impl Into<String>) -> Self {
        Self {
            access_token: access_token.into(),
            expires_at: None,
            refresh_token: None,
            rest: Map::new(),
        }
    }

    pub fn expires_at(mut self, time: SystemTime) -> Self {
        self.expires_at = Some(time.duration_since(UNIX_EPOCH).unwrap().as_secs());
        self
    }

    pub fn refresh_token(mut self, token: &str) -> Self {
        self.refresh_token = Some(token.to_owned());
        self
    }

    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.rest.insert(name.to_owned(), value.into());
        self
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        write(path.as_ref(), &serde_json::to_vec(self)?, 0o600)
    }
}

pub trait Writes {
    fn save(&self, name: &str, config: &Value) -> io::Result<()>;
    fn tokens_path(&self, name: &str) -> PathBuf;
    fn set_active_profile(&self, name: &str) -> io::Result<()>;
}

impl Writes for ConfigDir {
    fn save(&self, name: &str, config: &Value) -> io::Result<()> {
        let path = self.path().join("configs").join(format!("{name}.json"));
        write(&path, &serde_json::to_vec(config)?, 0o644)
    }

    fn tokens_path(&self, name: &str) -> PathBuf {
        self.path().join("credentials").join(format!("{name}.json"))
    }

    fn set_active_profile(&self, name: &str) -> io::Result<()> {
        write(&self.path().join("active_config"), name.as_bytes(), 0o644)
    }
}

/// Replaces the file in one step, so that a client never reads half of it.
fn write(path: &Path, bytes: &[u8], #[allow(unused_variables)] mode: u32) -> io::Result<()> {
    let directory = path.parent().unwrap();
    fs::create_dir_all(directory)?;
    let temporary = tempfile::NamedTempFile::new_in(directory)?;
    fs::write(&temporary, bytes)?;
    #[cfg(unix)]
    fs::set_permissions(
        &temporary,
        std::os::unix::fs::PermissionsExt::from_mode(mode),
    )?;
    temporary.persist(path)?;
    Ok(())
}

/// A temporary directory of profiles and of other files.
pub struct Files(tempfile::TempDir);

impl Files {
    pub fn new() -> Self {
        Self(tempfile::tempdir().expect("a directory"))
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    pub fn dir(&self) -> ConfigDir {
        ConfigDir::new(self.path())
    }

    /// Writes a file that only its owner can read.
    pub fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.path().join(path);
        fs::create_dir_all(path.parent().expect("a directory")).expect("a directory");
        fs::write(&path, text).expect("a file");
        #[cfg(unix)]
        set_mode(&path, 0o600);
        path
    }

    pub fn json(&self, path: &str) -> Value {
        serde_json::from_slice(&fs::read(self.path().join(path)).expect("a file")).expect("JSON")
    }
}

#[cfg(unix)]
pub fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("a mode");
}

/// A profile of a workload, whose identity token is in the file `identity_token`.
pub fn workload_profile(identity_token: impl AsRef<Path>) -> ProfileConfig {
    let source = IdentityTokenSource::file(identity_token.as_ref());
    ProfileConfig::new(OidcFederation::new("fdrl_1").identity_token(source)).organization_id("org")
}

/// A profile of a login, which is stored in `file`.
pub fn login_profile(file: impl AsRef<Path>) -> ProfileConfig {
    ProfileConfig::new(UserOAuth::new(file.as_ref()).client_id("client"))
}

pub fn expired_login() -> Tokens {
    Tokens::new("old")
        .refresh_token("refresh")
        .expires_at(UNIX_EPOCH)
}
