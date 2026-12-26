use std::io::{BufRead, BufReader};
use std::process::Command;
use std::time::Duration;

const PORT_PATH: &str = "/dev/ttyACM0";
const BAUD_RATE: u32 = 115_200;

fn set_volume(zone: f32, max_zone: f32) {
    let level = (zone / max_zone).clamp(0.0, 1.0);
    let _ = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{level:.2}")])
        .status();
}

fn toggle_playback() {
    Command::new("playerctl")
        .arg("play-pause")
        .status()
        .ok();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = serialport::new(PORT_PATH, BAUD_RATE)
        .timeout(Duration::from_millis(250))
        .open()?;

    // Discard any stale bytes queued before we opened the port
    port.clear(serialport::ClearBuffer::Input)?;

    let mut reader = BufReader::new(port);
    let mut buf = Vec::new();
    let max_zone: f32;

    loop {
        // Ping the Uno in case it was already booted and didn't DTR-reset
        let _ = reader.get_mut().write_all(b"PING\n");
        let _ = reader.get_mut().flush();

        buf.clear();
        if reader.read_until(b'\n', &mut buf).unwrap_or(0) > 0 {
            let line = String::from_utf8_lossy(&buf);
            if let Some(val_str) = line.trim().split("READY:").nth(1) {
                if let Ok(parsed) = val_str.trim().parse::<f32>() {
                    if parsed > 0.0 {
                        max_zone = parsed;
                        break;
                    }
                }
            }
        }
    }

    println!("Handshake complete (MAX_ZONE = {max_zone})");
    reader.get_mut().set_timeout(Duration::from_secs(3600))?;

    loop {
        buf.clear();
        if reader.read_until(b'\n', &mut buf)? == 0 {
            continue;
        }
        let line = String::from_utf8_lossy(&buf);
        let msg = line.trim();

        if let Some(rest) = msg.strip_prefix("ZONE:") {
            if let Some(num_str) = rest.split_whitespace().next() {
                if let Ok(zone) = num_str.parse::<f32>() {
                    set_volume(zone, max_zone);
                    println!("Volume changed to {:.0}%", (zone / max_zone).clamp(0.0, 1.0) * 100.0);
                }
            }
        } else if msg.starts_with("ACTIVE:") {
            toggle_playback();
            println!("Playback toggled");
        }
    }
}
