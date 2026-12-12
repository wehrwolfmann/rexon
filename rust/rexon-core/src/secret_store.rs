//! Secrets of the person in the desktop keyring — the freedesktop Secret
//! Service (`org.freedesktop.secrets`: GNOME Keyring, KWallet 6, KeePassXC).
//!
//! Why here and not on disk: a sign-in cookie opens the person's account on
//! a site. In a file it would be readable by every program of the user and
//! would land in backups. The keyring keeps it encrypted and unlocks it
//! together with the session; `secret-tool` shows the same items.
//!
//! What it is: the minimal client of the specification
//! (<https://specifications.freedesktop.org/secret-service-spec/latest/>) over
//! the zbus the core already has for one Plasma call — no new crates. The
//! secret goes over the session bus in the "plain" transfer, as with
//! `secret-tool`: the bus is the person's own.
//!
//! A locked keyring asks for its password with ITS OWN window (a prompt):
//! the call waits for it, so do not call from the interface thread.
//!
//! ⚠️ No value ever goes to the log or into an error: [`SecretError`] carries
//! only the class of the failure.

use std::collections::HashMap;
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

const BUS_NAME: &str = "org.freedesktop.secrets";
const SERVICE_PATH: &str = "/org/freedesktop/secrets";
const SERVICE_IFACE: &str = "org.freedesktop.Secret.Service";
const COLLECTION_IFACE: &str = "org.freedesktop.Secret.Collection";
const ITEM_IFACE: &str = "org.freedesktop.Secret.Item";
const PROMPT_IFACE: &str = "org.freedesktop.Secret.Prompt";
/// A bus call limit. The prompt itself is waited for without it: a person
/// typing the keyring password is not a hung service.
const CALL_TIMEOUT: Duration = Duration::from_secs(25);

/// Why the secret could not be read or written. No values inside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretError {
    /// There is no Secret Service on the session bus (no keyring daemon).
    NoService,
    /// The person closed the keyring password window.
    Dismissed,
    /// The service answered with an error (the class is in the text, no value).
    Other(String),
}

impl std::fmt::Display for SecretError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecretError::NoService => write!(f, "no Secret Service on the session bus"),
            SecretError::Dismissed => write!(f, "the keyring prompt was dismissed"),
            SecretError::Other(why) => write!(f, "Secret Service error: {why}"),
        }
    }
}

/// The secret struct of the specification: `(oayays)`.
type SecretStruct = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

fn other(e: impl std::fmt::Display) -> SecretError {
    SecretError::Other(e.to_string())
}

fn connect() -> Result<Connection, SecretError> {
    zbus::blocking::connection::Builder::session()
        .map(|b| b.method_timeout(CALL_TIMEOUT))
        .and_then(|b| b.build())
        .map_err(|_| SecretError::NoService)
}

fn call<B, R>(
    conn: &Connection,
    path: &str,
    iface: &str,
    method: &str,
    body: &B,
) -> Result<R, SecretError>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
    R: for<'d> serde::Deserialize<'d> + zbus::zvariant::Type,
{
    let reply = conn
        .call_method(Some(BUS_NAME), path, Some(iface), method, body)
        .map_err(|e| match e {
            zbus::Error::MethodError(name, _, _)
                if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown"
                    || name.as_str() == "org.freedesktop.DBus.Error.NameHasNoOwner" =>
            {
                SecretError::NoService
            }
            other => SecretError::Other(other.to_string()),
        })?;
    reply.body().deserialize::<R>().map_err(other)
}

/// A session with "plain" transfer.
fn open_session(conn: &Connection) -> Result<OwnedObjectPath, SecretError> {
    let (_out, session): (OwnedValue, OwnedObjectPath) = call(
        conn,
        SERVICE_PATH,
        SERVICE_IFACE,
        "OpenSession",
        &("plain", Value::from("")),
    )?;
    Ok(session)
}

/// Run a prompt (`/` — none needed) and wait for its answer.
fn run_prompt(conn: &Connection, prompt: &OwnedObjectPath) -> Result<(), SecretError> {
    if prompt.as_str() == "/" {
        return Ok(());
    }
    let proxy =
        zbus::blocking::Proxy::new(conn, BUS_NAME, prompt.as_str(), PROMPT_IFACE).map_err(other)?;
    // Subscribe BEFORE asking, otherwise a fast answer is missed.
    let mut signals = proxy.receive_signal("Completed").map_err(other)?;
    let _: () = call(conn, prompt.as_str(), PROMPT_IFACE, "Prompt", &("",))?;
    let Some(msg) = signals.next() else {
        return Err(SecretError::Other("prompt ended without an answer".into()));
    };
    let (dismissed, _result): (bool, OwnedValue) = msg.body().deserialize().map_err(other)?;
    if dismissed {
        Err(SecretError::Dismissed)
    } else {
        Ok(())
    }
}

fn unlock(conn: &Connection, objects: &[OwnedObjectPath]) -> Result<(), SecretError> {
    if objects.is_empty() {
        return Ok(());
    }
    let (_done, prompt): (Vec<OwnedObjectPath>, OwnedObjectPath) =
        call(conn, SERVICE_PATH, SERVICE_IFACE, "Unlock", &(objects,))?;
    run_prompt(conn, &prompt)
}

/// Items with exactly these attributes, unlocked (the keyring may ask).
fn find(
    conn: &Connection,
    attrs: &HashMap<&str, &str>,
) -> Result<Vec<OwnedObjectPath>, SecretError> {
    let (mut unlocked, locked): (Vec<OwnedObjectPath>, Vec<OwnedObjectPath>) =
        call(conn, SERVICE_PATH, SERVICE_IFACE, "SearchItems", &(attrs,))?;
    if !locked.is_empty() {
        unlock(conn, &locked)?;
        unlocked.extend(locked);
    }
    Ok(unlocked)
}

/// The secret stored under `attrs`; `None` — there is none.
pub fn lookup(attrs: &HashMap<&str, &str>) -> Result<Option<String>, SecretError> {
    let conn = connect()?;
    let items = find(&conn, attrs)?;
    let Some(item) = items.first() else {
        return Ok(None);
    };
    let session = open_session(&conn)?;
    let (_s, _params, value, _ctype): SecretStruct =
        call(&conn, item.as_str(), ITEM_IFACE, "GetSecret", &(&session,))?;
    Ok(Some(String::from_utf8_lossy(&value).into_owned()))
}

/// Store `secret` under `attrs` in the default keyring (replacing the old one).
pub fn store(label: &str, attrs: &HashMap<&str, &str>, secret: &str) -> Result<(), SecretError> {
    let conn = connect()?;
    let collection: OwnedObjectPath = call(
        &conn,
        SERVICE_PATH,
        SERVICE_IFACE,
        "ReadAlias",
        &("default",),
    )?;
    if collection.as_str() == "/" {
        return Err(SecretError::Other("no default keyring".into()));
    }
    unlock(&conn, std::slice::from_ref(&collection))?;
    let session = open_session(&conn)?;
    let attributes: HashMap<String, String> = attrs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut props: HashMap<&str, Value<'_>> = HashMap::new();
    props.insert("org.freedesktop.Secret.Item.Label", Value::from(label));
    props.insert(
        "org.freedesktop.Secret.Item.Attributes",
        Value::from(attributes),
    );
    let session_path: ObjectPath<'_> = session.as_ref();
    let secret: (ObjectPath<'_>, Vec<u8>, Vec<u8>, &str) = (
        session_path,
        Vec::new(),
        secret.as_bytes().to_vec(),
        "text/plain",
    );
    let (_item, prompt): (OwnedObjectPath, OwnedObjectPath) = call(
        &conn,
        collection.as_str(),
        COLLECTION_IFACE,
        "CreateItem",
        &(props, secret, true),
    )?;
    run_prompt(&conn, &prompt)
}

/// Remove every secret stored under `attrs`. Nothing stored — not an error.
pub fn clear(attrs: &HashMap<&str, &str>) -> Result<(), SecretError> {
    let conn = connect()?;
    for item in find(&conn, attrs)? {
        let prompt: OwnedObjectPath = call(&conn, item.as_str(), ITEM_IFACE, "Delete", &())?;
        run_prompt(&conn, &prompt)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live: writes, reads and removes a throwaway item in the session's
    /// keyring. Not part of the ordinary run (it touches the person's
    /// keyring): `cargo test -p rexon-core secret_store -- --ignored`.
    #[test]
    #[ignore]
    fn live_round_trip() {
        let attrs: HashMap<&str, &str> = [("application", "rexon"), ("service", "rexon-selftest")]
            .into_iter()
            .collect();
        store("Rexon self-test (safe to delete)", &attrs, "value-1").unwrap();
        assert_eq!(lookup(&attrs).unwrap().as_deref(), Some("value-1"));
        store("Rexon self-test (safe to delete)", &attrs, "value-2").unwrap();
        assert_eq!(lookup(&attrs).unwrap().as_deref(), Some("value-2"));
        clear(&attrs).unwrap();
        assert_eq!(lookup(&attrs).unwrap(), None);
    }

    #[test]
    fn errors_carry_no_values() {
        assert!(!SecretError::Dismissed.to_string().is_empty());
        assert_eq!(
            SecretError::NoService.to_string(),
            "no Secret Service on the session bus"
        );
    }
}
