use std::process::Command;

fn main() -> std::io::Result<()> {
    
    let mut child = Command::new("cloudflared")
        .args(["access", "tcp", "--hostname", "postgres.good-soup.dev", "--url", "localhost:15432"])
        .spawn()?; // starts it and returns immediately

    // do your work here
    std::thread::sleep(std::time::Duration::from_secs(5));

    child.kill()?; // stop it
    child.wait()?; // clean up the finished process
    Ok(())
}