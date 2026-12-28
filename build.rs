//! Versionszusatz für Entwicklungsstände und Ressourcen der Windows-Datei.
mod pilots;
use std::path::Path;
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8(output.stdout).ok()?.trim().to_owned())
}

// Bei gepackten Refs auch die Entstehung der losen Branch-Datei beobachten.
fn watch(name: &str) -> Option<()> {
    let path = git(&["rev-parse", "--git-path", name])?;
    let existing = Path::new(&path).ancestors().find(|p| p.exists())?;
    println!("cargo:rerun-if-changed={}", existing.display());
    Some(())
}

fn revision() -> Option<String> {
    // Ein Quellarchiv kann innerhalb eines fremden Repositorys liegen.
    if env!("CARGO_PKG_VERSION_PRE").is_empty() || !Path::new(".git").exists() {
        return None;
    }
    watch("HEAD")?;
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        watch(&branch)?;
        if let Some(path) = git(&["rev-parse", "--git-path", "packed-refs"])
            && Path::new(&path).is_file()
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let id = git(&["rev-parse", "--verify", "HEAD"])?;
    (id.len() >= 7 && id.bytes().all(|c| c.is_ascii_hexdigit())).then(|| id[..7].to_owned())
}

fn main() {
    pilots::prepare();
    println!("cargo:rerun-if-changed=paket/symbol.ico");
    let suffix = revision().map(|id| format!(" · {id}")).unwrap_or_default();
    println!("cargo:rustc-env=JETBLADE_GIT_SUFFIX={suffix}");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("paket/symbol.ico")
            .set("ProductName", "Jetblade")
            .set("FileDescription", "Jetblade");
        r.compile().expect("Symbol einbauen");
    }
}
