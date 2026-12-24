//! Updates (decision 0138, item 9). The workspace says which client belongs to it. The client takes one that is newer
//! than itself and signed with the key it was built with, checks every byte of the package, and puts it in its place.
//! A build without a key, which is anybody's own, takes none.

use crate::installed::{Installed, Kind};
use base64::{Engine, engine::general_purpose::STANDARD};
use ows_client::{Address, CallError, Client, Release};
use ring::{digest, signature};
use semver::Version;
use serde::Deserialize;
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
};

/// The public half of the key the project signs its releases with, in base64.
const KEY: Option<&str> = option_env!("OWS_RELEASE_KEY");

/// `DesktopManifest` of the contract.
#[derive(Deserialize)]
struct Manifest {
    product: String,
    version: Version,
    packages: Vec<Package>,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Package {
    name: String,
    system: String,
    arch: String,
    kind: String,
    size: u64,
    sha256: String,
}

/// A newer client, whose signature was good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub version: Version,
    pub size: u64,
    package: Package,
}

#[derive(Debug)]
pub enum Failed {
    /// The workspace, or where the package is published.
    Call(CallError),
    /// What arrived is not what was signed.
    Altered,
    /// The folder holds files that are not the client's, and would be replaced with it.
    Shared,
    /// It could not be put in its place.
    Computer(io::Error),
    /// The person wanted no more of it.
    Stopped,
}
impl From<CallError> for Failed {
    fn from(error: CallError) -> Self {
        Self::Call(error)
    }
}
impl From<io::Error> for Failed {
    fn from(error: io::Error) -> Self {
        Self::Computer(error)
    }
}

/// What the application does once a package was put in its place.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    /// It starts what is there now, and ends.
    Restart(PathBuf),
    /// It only ends: the installer waits for that, and starts the new one.
    End,
}

/// Whether this build hears of updates at all: it knows whose signature is good.
pub fn takes(_: &Installed) -> bool {
    KEY.is_some()
}

/// Whether the client puts a new one in its place itself. Debian's packages are its package manager's.
pub fn replaces(installed: &Installed) -> bool {
    installed.kind != Kind::Deb
}

/// The newer client the workspace gives out for this computer.
pub fn find(
    client: &Client,
    address: &Address,
    installed: &Installed,
) -> Result<Option<Update>, Failed> {
    let Some(key) = KEY.filter(|_| takes(installed)) else {
        return Ok(None);
    };
    let Some(release) = client.release(address)? else {
        return Ok(None);
    };
    newer(&release, key, ows_client::VERSION, installed.kind)
}

fn newer(
    release: &Release,
    key: &str,
    running: &str,
    kind: Kind,
) -> Result<Option<Update>, Failed> {
    let of = |text: &str| STANDARD.decode(text).map_err(|_| Failed::Altered);
    // A workspace whose client nobody signed offers one to people, and none to a client.
    let Some(signature) = &release.signature else {
        return Ok(None);
    };
    signature::UnparsedPublicKey::new(&signature::ED25519, of(key)?)
        .verify(release.manifest.as_bytes(), &of(signature)?)
        .map_err(|_| Failed::Altered)?;
    let manifest: Manifest =
        serde_json::from_str(&release.manifest).map_err(|_| Failed::Altered)?;
    let running = Version::parse(running).map_err(|_| Failed::Altered)?;
    if manifest.product != "open-workspace-desktop" || manifest.version <= running {
        return Ok(None);
    }
    let fits = |package: &Package| {
        package.system == ows_client::SYSTEM
            && package.arch == std::env::consts::ARCH
            && package.kind == kind.name()
    };
    Ok(manifest
        .packages
        .into_iter()
        .find(fits)
        .map(|package| Update {
            version: manifest.version,
            size: package.size,
            package,
        }))
}

/// Fetches the package into `folder` and checks it. `progress` hears how much is there and answers whether to go on.
pub fn fetch(
    client: &Client,
    address: &Address,
    update: &Update,
    folder: &Path,
    mut progress: impl FnMut(u64) -> bool,
) -> Result<PathBuf, Failed> {
    let folder = folder.join("updates");
    fs::create_dir_all(&folder)?;
    let package = &update.package;
    if package.name.contains(['/', '\\']) || package.name.starts_with('.') {
        return Err(Failed::Altered);
    }
    let path = folder.join(&package.name);
    if !same(&path, package) {
        // Only the one that is wanted is kept.
        for old in fs::read_dir(&folder)?.flatten() {
            let _ = fs::remove_file(old.path());
        }
        let more = |had, _| had <= package.size && progress(had);
        if !client.package(address, &package.name, &path, more)? {
            return Err(Failed::Stopped);
        }
        if !same(&path, package) {
            let _ = fs::remove_file(&path);
            return Err(Failed::Altered);
        }
    }
    Ok(path)
}

/// Takes away what was fetched and is no longer wanted, such as the package of the client that runs by now.
pub fn tidy(folder: &Path) {
    let _ = fs::remove_dir_all(folder.join("updates"));
}

fn same(path: &Path, package: &Package) -> bool {
    let hash = || {
        let mut file = File::open(path)?;
        if file.metadata()?.len() != package.size {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut hash = digest::Context::new(&digest::SHA256);
        let mut part = vec![0u8; 256 * 1024];
        loop {
            match file.read(&mut part)? {
                0 => break,
                read => hash.update(&part[..read]),
            }
        }
        io::Result::Ok(hash.finish())
    };
    let hex = |hash: digest::Digest| -> String {
        hash.as_ref()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    hash().is_ok_and(|hash| hex(hash) == package.sha256)
}

/// Puts a package that was fetched in the place of what runs. What runs goes on until the application ends.
pub fn install(package: &Path, installed: &Installed) -> Result<Next, Failed> {
    if !installed.is_alone() {
        return Err(Failed::Shared);
    }
    match installed.kind {
        Kind::Dmg => {
            let image = Image::attach(package)?;
            let new = image.0.join("Open Workspace.app");
            replace(&installed.root, |to| run("/usr/bin/ditto", &[&new, to]))?;
            Ok(Next::Restart(installed.root.clone()))
        }
        Kind::Archive => {
            replace(&installed.root, |to| {
                fs::create_dir(to)?;
                let options = ["--strip-components=1", "-C"].map(Path::new);
                run(
                    "tar",
                    &[Path::new("-xzf"), package, options[0], options[1], to],
                )
            })?;
            Ok(Next::Restart(installed.program.clone()))
        }
        Kind::Installer => {
            // It waits until the client has ended, replaces it and starts it again.
            Command::new(package).args(["/S", "/UPDATE"]).spawn()?;
            Ok(Next::End)
        }
        // The system's own package manager is the one that changes what it installed.
        Kind::Deb => Err(Failed::Computer(io::ErrorKind::Unsupported.into())),
    }
}

/// Makes the new one beside the old, and changes places only once it is whole.
fn replace(root: &Path, make: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let name = root
        .file_name()
        .ok_or(io::ErrorKind::InvalidInput)?
        .to_string_lossy();
    let (new, old) = (
        root.with_file_name(format!(".{name}.new")),
        root.with_file_name(format!(".{name}.old")),
    );
    for left in [&new, &old] {
        if left.exists() {
            fs::remove_dir_all(left)?;
        }
    }
    let made = make(&new).and_then(|()| fs::rename(root, &old));
    if let Err(error) = made {
        let _ = fs::remove_dir_all(&new);
        return Err(error);
    }
    if let Err(error) = fs::rename(&new, root) {
        fs::rename(&old, root)?;
        let _ = fs::remove_dir_all(&new);
        return Err(error);
    }
    // The client that still runs has its files open. What stays is taken away with the next update.
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

fn run(program: &str, arguments: &[&Path]) -> io::Result<()> {
    let ended = Command::new(program).args(arguments).output()?;
    if ended.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ended.stderr).trim().to_owned();
    Err(io::Error::other(format!("{program}: {said}")))
}

/// A disk image, for as long as it is needed.
struct Image(PathBuf);
impl Image {
    fn attach(package: &Path) -> io::Result<Self> {
        let at = package.with_extension("image");
        fs::create_dir_all(&at)?;
        let image = Self(at);
        let words = [
            "attach",
            "-nobrowse",
            "-readonly",
            "-noautoopen",
            "-quiet",
            "-mountpoint",
        ];
        let mut arguments: Vec<_> = words.iter().map(Path::new).collect();
        arguments.extend([image.0.as_path(), package]);
        run("/usr/bin/hdiutil", &arguments)?;
        Ok(image)
    }
}
impl Drop for Image {
    fn drop(&mut self) {
        let words = ["detach", "-force", "-quiet"].map(Path::new);
        let _ = run("/usr/bin/hdiutil", &[words[0], &self.0, words[1], words[2]]);
        let _ = fs::remove_dir(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Folder;
    use ows_client::testing::{answer, workspace};
    use ring::signature::{Ed25519KeyPair, KeyPair};

    const PACKAGE: &str = "the new client";

    fn kind() -> Kind {
        match ows_client::SYSTEM {
            "macos" => Kind::Dmg,
            "windows" => Kind::Installer,
            _ => Kind::Archive,
        }
    }

    /// A release of `version`, signed with the key whose public half comes with it.
    fn release(version: &str) -> (Release, String) {
        let pair = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
        let hash = digest::digest(&digest::SHA256, PACKAGE.as_bytes());
        let hash: String = hash
            .as_ref()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let package = |kind: &str| {
            serde_json::json!({
                "name": format!("client.{kind}"), "system": ows_client::SYSTEM, "arch": std::env::consts::ARCH,
                "kind": kind, "size": PACKAGE.len(), "sha256": hash,
            })
        };
        let manifest = serde_json::json!({
            "product": "open-workspace-desktop", "version": version,
            "packages": [package("another"), package(kind().name())],
        })
        .to_string();
        let signature = STANDARD.encode(pair.sign(manifest.as_bytes()));
        let release = Release {
            manifest,
            signature: Some(signature),
        };
        (release, STANDARD.encode(pair.public_key()))
    }

    #[test]
    fn only_a_newer_client_with_a_good_signature_is_taken() {
        let (good, key) = release("1.2.0");
        let found = |release: &Release, running| newer(release, &key, running, kind());
        let update = found(&good, "1.1.9").unwrap().unwrap();
        assert_eq!(update.version, Version::new(1, 2, 0));
        assert_eq!(update.package.kind, kind().name());
        // A preview comes before its release, and an older client is never put in the place of a newer one.
        assert!(found(&good, "1.2.0-beta.1").unwrap().is_some());
        assert_eq!(found(&good, "1.2.0").unwrap(), None);
        assert_eq!(found(&good, "2.0.0").unwrap(), None);

        let unsigned = Release {
            signature: None,
            ..good.clone()
        };
        assert_eq!(found(&unsigned, "1.0.0").unwrap(), None);
        let altered = Release {
            manifest: good.manifest.replace("1.2.0", "9.2.0"),
            ..good.clone()
        };
        assert!(matches!(found(&altered, "1.0.0"), Err(Failed::Altered)));
        let (_, another) = (0, STANDARD.encode([9; 32]));
        let of_another = newer(&good, &another, "1.0.0", kind());
        assert!(matches!(of_another, Err(Failed::Altered)));
    }

    #[test]
    fn a_package_that_is_not_the_signed_one_is_thrown_away() {
        let (good, key) = release("1.2.0");
        let update = newer(&good, &key, "1.0.0", kind()).unwrap().unwrap();
        let folder = Folder::new("update");
        let (address, asked) = workspace(vec![
            answer("200 OK", "", "the old client"),
            answer("200 OK", "", PACKAGE),
        ]);
        let client = Client::default();
        let fetch = || fetch(&client, &address, &update, &folder.0, |_| true);
        assert!(matches!(fetch(), Err(Failed::Altered)));
        assert_eq!(fs::read_dir(folder.0.join("updates")).unwrap().count(), 0);
        let path = fetch().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), PACKAGE);
        // One that is there already is not fetched again: nothing answers any more.
        assert_eq!(fetch().unwrap(), path);
        assert_eq!(asked.iter().count(), 2);
    }

    #[test]
    fn the_new_one_takes_the_place_only_once_it_is_whole() {
        let folder = Folder::new("replace");
        let root = folder.0.join("Open Workspace.app");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("version"), "old").unwrap();
        let version = || fs::read_to_string(root.join("version")).unwrap();
        let failed = replace(&root, |to| {
            fs::create_dir(to)?;
            Err(io::ErrorKind::StorageFull.into())
        });
        assert!(failed.is_err());
        assert_eq!(version(), "old");
        replace(&root, |to| {
            fs::create_dir(to)?;
            fs::write(to.join("version"), "new")
        })
        .unwrap();
        assert_eq!(version(), "new");
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }
}
