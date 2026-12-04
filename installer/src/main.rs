use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const OWNER_REPO: &str = "liuxium-labs/Coffee";
const ASSET_X64: &str = "Coffee-Installer-x86_64.exe";
const ASSET_ARM64: &str = "Coffee-Installer-Arm_Aarch64.exe";
const ASSET_X86: &str = "Coffee-Installer-x86.exe";

fn native_architecture() -> &'static str {
    let reported = std::env::var("PROCESSOR_ARCHITEW6432")
        .or_else(|_| std::env::var("PROCESSOR_ARCHITECTURE"))
        .unwrap_or_default()
        .to_ascii_uppercase();

    if reported.contains("ARM64") {
        "arm64"
    } else if reported.contains("AMD64") || reported.contains("X64") {
        "x64"
    } else {
        "x86"
    }
}

fn curl_path() -> PathBuf {
    let system = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let bundled = PathBuf::from(&system).join("System32").join("curl.exe");
    if bundled.exists() {
        bundled
    } else {
        PathBuf::from("curl.exe")
    }
}

fn download(url: &str, target: &PathBuf) -> Result<(), String> {
    let status = Command::new(curl_path())
        .arg("--location")
        .arg("--fail")
        .arg("--retry")
        .arg("3")
        .arg("--retry-delay")
        .arg("2")
        .arg("--progress-bar")
        .arg("--output")
        .arg(target)
        .arg(url)
        .status()
        .map_err(|e| format!("could not start curl: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("download failed with exit code {:?}", status.code()))
    }
}

fn pause() {
    println!();
    print!("Press Enter to close. ");
    let _ = io::stdout().flush();
    let mut sink = String::new();
    let _ = io::stdin().read_line(&mut sink);
}

fn run() -> Result<(), String> {
    let arch = native_architecture();
    let asset = match arch {
        "arm64" => ASSET_ARM64,
        "x64" => ASSET_X64,
        _ => ASSET_X86,
    };
    let url = format!(
        "https://github.com/{}/releases/latest/download/{}",
        OWNER_REPO, asset
    );

    println!("Coffee Setup");
    println!();
    println!("Windows architecture detected: {}", arch);
    println!("Fetching the latest release.");
    println!();

    let temp = std::env::var("TEMP")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let target = temp.join(asset);

    download(&url, &target)?;

    let size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    if size < 1024 {
        return Err("the downloaded file is too small to be an installer".to_string());
    }

    println!();
    println!("Starting the installer.");

    let status = Command::new(&target)
        .status()
        .map_err(|e| format!("could not start the installer: {}", e))?;

    let _ = std::fs::remove_file(&target);

    if status.success() {
        println!("Done.");
        Ok(())
    } else {
        Err(format!(
            "the installer exited with code {:?}",
            status.code()
        ))
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!();
            eprintln!("Coffee could not be installed.");
            eprintln!("{}", error);
            eprintln!();
            eprintln!(
                "You can download it manually from https://github.com/{}/releases/latest",
                OWNER_REPO
            );
            pause();
            ExitCode::FAILURE
        }
    }
}
