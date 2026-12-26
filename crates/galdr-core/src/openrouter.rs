//! OpenRouter: many models with a single account. The user accepts in the browser and
//! Galdr receives a key of its own (OAuth with PKCE).

use crate::config::{Config, EngineKind};
use crate::settings::{self, Change};
use crate::{engine, keys};
use anyhow::{Context, Result, bail};
use base64::{Engine as _, prelude::BASE64_URL_SAFE_NO_PAD};
use form_urlencoded::Serializer;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// The user may have to create an account.
const PATIENCE: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
}

impl std::fmt::Display for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// The models that can transcribe, by name. The list is public.
pub fn models(url: &str) -> Result<Vec<Model>> {
    let list = engine::get(&format!("{url}/audio/transcriptions/models"))?;
    let word = |v: &Value| v.as_str().map(String::from);
    let read = |model: &Value| {
        let id = word(&model["id"])?;
        let name = word(&model["name"]).unwrap_or_else(|| id.clone());
        Some(Model { id, name })
    };
    let models = list["data"].as_array().context("OpenRouter: no models")?;
    let mut models: Vec<Model> = models.iter().filter_map(read).collect();
    models.sort_by_cached_key(|model| model.name.to_lowercase());
    Ok(models)
}

/// The next dictation uses it.
pub fn save_model(id: &str) -> Result<()> {
    Change {
        engine: Some(EngineKind::OpenRouter.word()),
        openrouter_model: Some(id.into()),
        ..Default::default()
    }
    .save()
}

/// Shows this model first, or no longer.
pub fn save_favorite(id: &str, on: bool) -> Result<()> {
    let mut favorites = Config::load()?.openrouter.favorites;
    favorites.retain(|favorite| favorite != id);
    if on {
        favorites.push(id.into());
    }
    let favorites: toml_edit::Array = favorites.into_iter().collect();
    settings::edit(|file| {
        settings::set(settings::table(file, "openrouter")?, "favorites", favorites);
        Ok(false)
    })
}

/// Opens the browser, waits for the answer and keeps the key. `cancelled` ends the wait.
pub fn connect(url: &str, cancelled: &AtomicBool) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let back = format!(
        "http://localhost:{}/callback",
        listener.local_addr()?.port()
    );
    let (secret, state) = (random()?, random()?);
    let challenge = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&secret));
    let query = Serializer::new(String::new())
        .append_pair("callback_url", &back)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("key_label", "Galdr")
        .append_pair("state", &state)
        .finish();
    let site = url.trim_end_matches("/api/v1");
    open::that_detached(format!("{site}/auth?{query}")).context("cannot open the browser")?;

    let start = Instant::now();
    while !cancelled.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                // Anything else than the answer is ignored: a browser also asks for an icon.
                let Ok(Some((code, stream))) = answer(stream, &state) else {
                    continue;
                };
                let done = exchange(url, &code?, &secret)
                    .and_then(|key| keys::store(keys::OPENROUTER, &key));
                let _ = say(stream, &done);
                return done;
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            Err(e) => return Err(e.into()),
        }
        if start.elapsed() > PATIENCE {
            bail!("no answer from the browser");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    bail!("cancelled")
}

type Answer = (Result<String>, TcpStream);

/// The code sent back by OpenRouter, if this is what the browser brings.
fn answer(stream: TcpStream, state: &str) -> Result<Option<Answer>> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut lines = BufReader::new(&stream).take(16 * 1024).lines();
    let request = lines.next().context("nothing asked")??;
    // The browser must have said everything before it is answered.
    while lines
        .next()
        .transpose()?
        .is_some_and(|line| !line.is_empty())
    {}
    drop(lines);
    match read_request(&request, state) {
        Some(Err(e)) => {
            let refused = Err(e);
            say(stream.try_clone()?, &refused)?;
            Ok(Some((refused.map(|()| String::new()), stream)))
        }
        Some(Ok(code)) => Ok(Some((Ok(code), stream))),
        None => {
            (&stream).write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )?;
            Ok(None)
        }
    }
}

fn read_request(request: &str, state: &str) -> Option<Result<String>> {
    let query = request.strip_prefix("GET /callback?")?.split(' ').next()?;
    let find = |name: &str| {
        form_urlencoded::parse(query.as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    if let Some(error) = find("error") {
        return Some(Err(anyhow::anyhow!("OpenRouter: {error}")));
    }
    // Without the right state, it does not come from what was opened here.
    (find("state")? == state).then_some(())?;
    Some(Ok(find("code")?))
}

fn say(mut stream: TcpStream, done: &Result<()>) -> Result<()> {
    let words = match done {
        Ok(()) => "Galdr is connected to OpenRouter. You can close this tab.",
        Err(_) => "Galdr could not connect to OpenRouter. Go back to Galdr to see why.",
    };
    let page = format!(
        "<!doctype html><meta charset=utf-8><meta name=color-scheme content=\"light dark\"><title>Galdr</title><p style=\"font:1.2rem system-ui;margin:4rem\">{words}"
    );
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
        page.len()
    )?;
    Ok(())
}

fn exchange(url: &str, code: &str, secret: &str) -> Result<String> {
    let body = json!({
        "code": code,
        "code_verifier": secret,
        "code_challenge_method": "S256",
    });
    let reply = engine::agent()
        .post(format!("{url}/auth/keys"))
        .config()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .send_json(&body);
    let reply = engine::read("OpenRouter", reply)?;
    let key = reply["key"].as_str().context("OpenRouter gave no key")?;
    Ok(key.into())
}

fn random() -> Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no random numbers: {e}"))?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_expected_answer_is_taken() {
        let read = |request: &str| read_request(request, "s1");
        let code = read("GET /callback?code=a%2Bb&state=s1 HTTP/1.1");
        assert_eq!(code.unwrap().unwrap(), "a+b");
        assert!(read("GET /callback?code=a&state=other HTTP/1.1").is_none());
        assert!(read("GET /callback?code=a HTTP/1.1").is_none());
        assert!(read("GET /favicon.ico HTTP/1.1").is_none());
        let refused = read("GET /callback?error=access_denied HTTP/1.1");
        assert!(refused.unwrap().is_err());
    }
}
