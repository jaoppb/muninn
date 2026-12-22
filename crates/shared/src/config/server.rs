//! Where the server listens, where its data lives and the address people reach it at.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use url::{Host, Url};

use super::error::InvalidValue;
use super::source::Source;

/// Settings of the HTTP server and its data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    listen: ListenAddress,
    database: DatabasePath,
    public_url: PublicUrl,
}

impl ServerConfig {
    pub(super) fn read(source: &mut Source<'_>, database: Option<DatabasePath>) -> Option<Self> {
        let listen = source.optional("MUNINN_LISTEN_ADDR", ListenAddress::parse);
        let public_url = source.required("MUNINN_PUBLIC_URL", PublicUrl::parse);
        Some(Self {
            listen: listen?,
            database: database?,
            public_url: public_url?,
        })
    }

    /// The socket address to bind.
    #[must_use]
    pub const fn listen(&self) -> SocketAddr {
        self.listen.0
    }

    /// The database file.
    #[must_use]
    pub const fn database(&self) -> &DatabasePath {
        &self.database
    }

    /// The origin people reach the server at.
    #[must_use]
    pub const fn public_url(&self) -> &PublicUrl {
        &self.public_url
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ListenAddress(SocketAddr);

impl ListenAddress {
    fn parse(value: &str) -> Result<Self, InvalidValue> {
        let address = value.parse().map(Self);
        address.map_err(|_| InvalidValue::ListenAddress)
    }
}

impl Default for ListenAddress {
    fn default() -> Self {
        Self(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080))
    }
}

/// The database file, inside a directory that exists. The file itself may not exist yet.
///
/// Parsing checks the text; [`DatabasePath::refusal`] then asks the filesystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabasePath(PathBuf);

impl DatabasePath {
    pub(super) fn parse(value: &str) -> Result<Self, InvalidValue> {
        let file = (!value.ends_with(MAIN_SEPARATOR)).then(|| Self(value.into()));
        file.ok_or(InvalidValue::DatabaseIsDirectory)
    }

    /// Why the filesystem cannot hold the database here, if it cannot. Creates nothing.
    pub(super) async fn refusal(&self) -> Option<InvalidValue> {
        let directory = is_directory(&self.0).await;
        let inside = is_directory(&parent_of(&self.0)).await;
        let missing = (!inside).then_some(InvalidValue::DatabaseParentMissing);
        directory
            .then_some(InvalidValue::DatabaseIsDirectory)
            .or(missing)
    }

    /// The path as configured.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// An origin: scheme, host and port. It is `https` unless the host is this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicUrl(Url);

impl PublicUrl {
    fn parse(value: &str) -> Result<Self, InvalidValue> {
        let url = Url::parse(value).map_err(|_| InvalidValue::PublicUrl)?;
        let url = Some(url).filter(is_origin);
        let url = url.ok_or(InvalidValue::PublicUrl)?;
        let secure = url.scheme() == "https" || is_loopback(&url);
        secure
            .then_some(Self(url))
            .ok_or(InvalidValue::InsecurePublicUrl)
    }

    /// The URL, normalised, with a `/` path.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

async fn is_directory(path: &Path) -> bool {
    // Inline, so arch-lint sees `is_dir` reads fetched metadata and does no IO.
    tokio::fs::metadata(path)
        .await
        .is_ok_and(|metadata| metadata.is_dir())
}

/// The directory holding `file`; a bare file name is in the current one.
fn parent_of(file: &Path) -> PathBuf {
    let mut holder = Path::new(".").join(file);
    holder.pop();
    holder
}

fn is_origin(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(domain)) => domain == "localhost",
        Some(Host::Ipv4(address)) => address.is_loopback(),
        Some(Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    }
}
