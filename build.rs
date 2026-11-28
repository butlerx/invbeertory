//! Embeds the beer inventory into the build.
//!
//! With `SPREADSHEET_ID` and `GOOGLE_SERVICE_ACCOUNT_KEY` (or
//! `GOOGLE_ACCESS_TOKEN`) set, the inventory is pulled from the Google Sheet.
//! Without them the sample in `fixtures/` is used, so local dev, tests and
//! fork PRs still build.
//!
//! The result is written to `$OUT_DIR/inventory.csv` with `snake_case`
//! headers, which `src/storage/stock.rs` embeds with `include_str!`.

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use ring::{
    rand::SystemRandom,
    signature::{RsaKeyPair, RSA_PKCS1_SHA256},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const FIXTURE: &str = "fixtures/inventory.sample.csv";
const SHEETS_API: &str = "https://sheets.googleapis.com/v4/spreadsheets";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/spreadsheets.readonly";

fn main() -> Result<()> {
    for var in [
        "SPREADSHEET_ID",
        "SHEET_NAME",
        "GOOGLE_SERVICE_ACCOUNT_KEY",
        "GOOGLE_ACCESS_TOKEN",
        "INVENTORY_FILE",
    ] {
        println!("cargo::rerun-if-env-changed={var}");
    }
    println!("cargo::rerun-if-changed={FIXTURE}");

    // INVENTORY_FILE pins one fetch across several builds (the wasm app and
    // the native prerenderer must embed the same data, or hydration breaks):
    // the first build writes it, later builds read it.
    let cache = var("INVENTORY_FILE").map(PathBuf::from);
    if let Some(cache) = &cache {
        println!("cargo::rerun-if-changed={}", cache.display());
    }

    let csv = if let Some(cached) = cache.as_ref().filter(|cache| cache.exists()) {
        fs::read_to_string(cached)?
    } else if let Some(id) = var("SPREADSHEET_ID") {
        let csv = fetch_sheet(&id)?;
        if let Some(cache) = &cache {
            fs::write(cache, &csv)?;
        }
        csv
    } else {
        println!("cargo::warning=SPREADSHEET_ID not set, building with the sample inventory in {FIXTURE}");
        fs::read_to_string(FIXTURE)?
    };

    let out = PathBuf::from(env::var("OUT_DIR")?).join("inventory.csv");
    fs::write(out, csv)?;
    Ok(())
}

/// Reads an env var, treating empty as unset (CI passes empty secrets on forks).
fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

fn fetch_sheet(id: &str) -> Result<String> {
    let token = match var("GOOGLE_ACCESS_TOKEN") {
        Some(token) => token,
        None => service_account_token(
            &var("GOOGLE_SERVICE_ACCOUNT_KEY")
                .ok_or("SPREADSHEET_ID is set but GOOGLE_SERVICE_ACCOUNT_KEY is not")?,
        )?,
    };
    let api = format!("{SHEETS_API}/{id}");

    let sheet = match var("SHEET_NAME") {
        Some(name) => name,
        None => get_json(&api, &token, &[("fields", "sheets.properties.title")])?["sheets"][0]
            ["properties"]["title"]
            .as_str()
            .ok_or("spreadsheet has no tabs")?
            .to_owned(),
    };

    let range = format!("'{sheet}'");
    let response = get_json(
        &format!("{api}/values:batchGet"),
        &token,
        &[
            ("ranges", range.as_str()),
            ("valueRenderOption", "UNFORMATTED_VALUE"),
        ],
    )?;
    let rows = response["valueRanges"][0]["values"]
        .as_array()
        .ok_or_else(|| format!("sheet '{sheet}' is empty"))?;

    let csv = to_csv(rows)?;
    let beers = csv.lines().count().saturating_sub(1);
    if beers == 0 {
        return Err(format!("sheet '{sheet}' has a header but no beers").into());
    }
    println!("cargo::warning=Embedded {beers} beers from sheet '{sheet}'");
    Ok(csv)
}

#[derive(Deserialize)]
struct ServiceAccountKey {
    client_email: String,
    private_key: String,
}

/// Exchanges a service account key for an access token (OAuth JWT bearer grant).
fn service_account_token(key_json: &str) -> Result<String> {
    let key: ServiceAccountKey = serde_json::from_str(key_json).map_err(|e| {
        format!("GOOGLE_SERVICE_ACCOUNT_KEY is not a service account JSON key: {e}")
    })?;
    let der = STANDARD.decode(
        key.private_key
            .lines()
            .filter(|line| !line.starts_with("-----"))
            .collect::<String>(),
    )?;
    let pair = RsaKeyPair::from_pkcs8(&der).map_err(|e| format!("invalid private_key: {e}"))?;

    let iat = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"RS256","typ":"JWT"}"#);
    let claims = URL_SAFE_NO_PAD.encode(
        json!({
            "iss": key.client_email,
            "scope": SCOPE,
            "aud": TOKEN_URL,
            "iat": iat,
            "exp": iat + 600,
        })
        .to_string(),
    );
    let signing_input = format!("{header}.{claims}");
    let mut signature = vec![0; pair.public().modulus_len()];
    pair.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        signing_input.as_bytes(),
        &mut signature,
    )
    .map_err(|e| format!("failed to sign token request: {e}"))?;
    let assertion = format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(signature));

    let response = ureq::post(TOKEN_URL)
        .config()
        .http_status_as_error(false)
        .build()
        .send_form([
            ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
            ("assertion", assertion.as_str()),
        ])?;
    let body = read_json(response, TOKEN_URL)?;
    Ok(body["access_token"]
        .as_str()
        .ok_or("token response had no access_token")?
        .to_owned())
}

fn get_json(url: &str, token: &str, query: &[(&str, &str)]) -> Result<Value> {
    let response = ureq::get(url)
        .header("Authorization", format!("Bearer {token}"))
        .query_pairs(query.iter().copied())
        .config()
        .http_status_as_error(false)
        .build()
        .call()?;
    read_json(response, url)
}

/// Parses a JSON body, turning non-2xx responses into errors that keep
/// Google's message (e.g. "The caller does not have permission").
fn read_json(mut response: ureq::http::Response<ureq::Body>, url: &str) -> Result<Value> {
    let status = response.status();
    let body = response.body_mut().read_to_string()?;
    if !status.is_success() {
        return Err(format!("{url} returned {status}: {body}").into());
    }
    Ok(serde_json::from_str(&body)?)
}

/// Converts the sheet's rows to CSV: `snake_case` headers, rows padded to the
/// header width (the API drops trailing empty cells), blank rows skipped.
fn to_csv(rows: &[Value]) -> Result<String> {
    let (header, rows) = rows.split_first().ok_or("sheet has no header row")?;
    let header: Vec<String> = header
        .as_array()
        .ok_or("header row is not a list")?
        .iter()
        .map(|cell| snake_case(&cell_text(cell)))
        .collect();

    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.write_record(&header)?;
    for row in rows {
        let cells: Vec<String> = row
            .as_array()
            .map_or_else(Vec::new, |cells| cells.iter().map(cell_text).collect());
        if cells.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        writer.write_record((0..header.len()).map(|i| cells.get(i).map_or("", String::as_str)))?;
    }
    Ok(String::from_utf8(writer.into_inner()?)?)
}

/// Checkboxes come back as JSON booleans and are written as `true`/`false`.
fn cell_text(cell: &Value) -> String {
    match cell {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// `Barrel Aged`, `barrelAged` and `barrel_aged` all become `barrel_aged`.
fn snake_case(header: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in header.trim().chars() {
        if c.is_ascii_alphanumeric() {
            if c.is_ascii_uppercase() && prev_lower {
                out.push('_');
            }
            prev_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
            out.push(c.to_ascii_lowercase());
        } else {
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            prev_lower = false;
        }
    }
    out.trim_end_matches('_').to_owned()
}
