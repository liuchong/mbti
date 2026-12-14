use mbti::account_store::unix_time;
use mbti::entitlement::{default_product_id_for_plan, CommercialConfig};
use mbti::license::{generate_keypair, issue_license, verify_license, LicensePayload};
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("license") {
        if let Err(err) = run_license_cli(&args[1..]) {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
        return;
    }

    if let Err(error) = mbti::run_desktop_server() {
        eprintln!("MBTI server failed: {error}");
        std::process::exit(1);
    }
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
            let mut plan_code = String::from("pro_lifetime");
            let mut order_id = String::new();
            let mut days: i64 = 365;
            let mut holder = String::new();
            let mut signing_key = CommercialConfig::from_env()
                .license_signing_key_hex
                .unwrap_or_default();

            let mut idx = 1usize;
            while idx < args.len() {
                match args[idx].as_str() {
                    "--plan" => {
                        idx += 1;
                        plan_code = args
                            .get(idx)
                            .cloned()
                            .ok_or_else(|| "--plan requires value".to_string())?;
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
            let expires_at = match plan_code.as_str() {
                "pro_annual" => Some(now + days.max(1) * 86_400),
                "pro_lifetime" => None,
                other => return Err(format!("unsupported --plan {other}")),
            };
            let payload = LicensePayload {
                product_id: default_product_id_for_plan(&plan_code).to_string(),
                plan_code,
                order_id,
                issued_at: now,
                expires_at,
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
