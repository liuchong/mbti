use mbti::account_store::unix_time;
use mbti::entitlement::{CommercialConfig, ServerMode, SKU_PASS_30D, SKU_PASS_365D};
use mbti::license::{generate_keypair, issue_license, verify_license, LicensePayload};
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("license") => {
            if let Err(err) = run_license_cli(&args[1..]) {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        }
        Some("serve") => {
            if let Err(err) = run_serve_cli(&args[1..]) {
                eprintln!("MBTI server failed: {err}");
                std::process::exit(1);
            }
        }
        Some("desktop") => {
            if let Err(err) = mbti::run_desktop_server() {
                eprintln!("MBTI desktop server failed: {err}");
                std::process::exit(1);
            }
        }
        #[cfg(feature = "cloud-server")]
        Some("purge-guests") => {
            if let Err(err) = run_purge_guests(&args[1..]) {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        }
        _ => {
            if let Err(error) = mbti::run_desktop_server() {
                eprintln!("MBTI server failed: {error}");
                std::process::exit(1);
            }
        }
    }
}

fn run_serve_cli(args: &[String]) -> std::io::Result<()> {
    let mut mode: Option<ServerMode> = None;
    let mut addr: Option<String> = None;
    let mut data_dir: Option<std::path::PathBuf> = None;

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--mode" => {
                idx += 1;
                if let Some(val) = args.get(idx) {
                    mode = Some(ServerMode::parse(val));
                }
            }
            "--addr" => {
                idx += 1;
                if let Some(val) = args.get(idx) {
                    addr = Some(val.clone());
                }
            }
            "--data-dir" => {
                idx += 1;
                if let Some(val) = args.get(idx) {
                    data_dir = Some(std::path::PathBuf::from(val));
                }
            }
            _ => {}
        }
        idx += 1;
    }

    mbti::server::run_server_with_options(mode, addr, data_dir)
}

#[cfg(feature = "cloud-server")]
fn run_purge_guests(args: &[String]) -> Result<(), String> {
    let mut days: i64 = 30;
    let mut idx = 0usize;
    while idx < args.len() {
        if args[idx] == "--days" {
            idx += 1;
            if let Some(val) = args.get(idx) {
                days = val.parse::<i64>().map_err(|_| "--days must be integer")?;
            }
        }
        idx += 1;
    }
    let data_dir = env::var("MBTI_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("data"));
    let store = mbti::cloud_store::SqliteCloudRepository::new(data_dir.join("cloud.sqlite3"));
    store.initialize().map_err(|e| e.to_string())?;
    let cutoff = unix_time() - days.max(1) * 86_400;
    let purged = store
        .purge_expired_guests(cutoff)
        .map_err(|e| e.to_string())?;
    println!("purged {purged} guest rows older than {days} days");
    Ok(())
}

fn run_license_cli(args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("usage: mbti license <keygen|issue|verify> ...".to_string());
    };
    match sub {
        "keygen" => {
            let (signing_hex, verifying_hex) = generate_keypair()?;
            println!("MBTI_LICENSE_SIGNING_KEY_HEX={signing_hex}");
            println!("MBTI_LICENSE_PUBKEY_HEX={verifying_hex}");
            Ok(())
        }
        "issue" => {
            let mut sku_code = String::from(SKU_PASS_30D);
            let mut order_id = String::new();
            let mut days: i64 = 30;
            let mut holder = String::new();
            let mut redeem_days: Option<i64> = None;
            let mut signing_key = CommercialConfig::from_env()
                .license_signing_key_hex
                .unwrap_or_default();

            let mut idx = 1usize;
            while idx < args.len() {
                match args[idx].as_str() {
                    "--sku" | "--plan" => {
                        idx += 1;
                        sku_code = args
                            .get(idx)
                            .cloned()
                            .ok_or_else(|| "--sku requires value".to_string())?;
                        if sku_code == SKU_PASS_365D {
                            days = 365;
                        } else if sku_code == SKU_PASS_30D {
                            days = 30;
                        }
                    }
                    "--order" => {
                        idx += 1;
                        order_id = args
                            .get(idx)
                            .cloned()
                            .ok_or_else(|| "--order requires value".to_string())?;
                    }
                    "--days" => {
                        idx += 1;
                        let raw = args
                            .get(idx)
                            .ok_or_else(|| "--days requires value".to_string())?;
                        days = raw
                            .parse::<i64>()
                            .map_err(|_| "--days must be integer".to_string())?;
                    }
                    "--redeem-days" => {
                        idx += 1;
                        let raw = args
                            .get(idx)
                            .ok_or_else(|| "--redeem-days requires value".to_string())?;
                        redeem_days = Some(
                            raw.parse::<i64>()
                                .map_err(|_| "--redeem-days must be integer".to_string())?,
                        );
                    }
                    "--holder" => {
                        idx += 1;
                        holder = args
                            .get(idx)
                            .cloned()
                            .ok_or_else(|| "--holder requires value".to_string())?;
                    }
                    "--signing-key" => {
                        idx += 1;
                        signing_key = args
                            .get(idx)
                            .cloned()
                            .ok_or_else(|| "--signing-key requires value".to_string())?;
                    }
                    other => return Err(format!("unknown flag: {other}")),
                }
                idx += 1;
            }
            if signing_key.trim().is_empty() {
                return Err(
                    "missing signing key: pass --signing-key or set MBTI_LICENSE_SIGNING_KEY_HEX"
                        .to_string(),
                );
            }
            if order_id.trim().is_empty() {
                return Err("missing --order <ORDER_ID>".to_string());
            }
            let now = unix_time();
            let payload = LicensePayload {
                sku_code,
                grant_days: days.clamp(1, 3650),
                order_id,
                issued_at: now,
                redeem_before: redeem_days.map(|d| now + d.max(1) * 86_400),
                holder,
            };
            let token = issue_license(&signing_key, &payload)?;
            println!("{token}");
            Ok(())
        }
        "verify" => {
            let token = args.get(1).ok_or_else(|| {
                "usage: mbti license verify <LICENSE_KEY> [--pubkey <HEX>]".to_string()
            })?;
            let mut pubkey = CommercialConfig::from_env()
                .license_pubkey_hex
                .unwrap_or_default();
            if args.get(2).map(String::as_str) == Some("--pubkey") {
                pubkey = args
                    .get(3)
                    .cloned()
                    .ok_or_else(|| "--pubkey requires value".to_string())?;
            }
            let payload = verify_license(&pubkey, token, unix_time())
                .map_err(|e| format!("{:?}: {}", e, e.message()))?;
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_default()
            );
            Ok(())
        }
        other => Err(format!("unknown license subcommand: {other}")),
    }
}
