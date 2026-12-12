//! Recorded answers for the robot's stand (`REXON_NET_REPLAY`): the live
//! transports answer from a folder and never reach the network. One test
//! only — the variable is the process's.

use rexon_core::net::{replay, replay_conditional, NetError, NetIo, UreqNet, REPLAY_ENV};

#[test]
fn recorded_answers_replace_the_network() {
    let dir = std::env::temp_dir().join(format!("rexon-net-replay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("pic.bin"), [1u8, 2, 3, 4, 5]).unwrap();
    std::fs::write(
        dir.join("index.json"),
        r#"{"answers": [
            {"url": "https://example.org/a.json", "text": "{\"ok\":1}",
             "headers": {"ETag": "\"e1\"", "x-ratelimit-remaining": "41"}},
            {"url": "https://example.org/pic.bin", "file": "pic.bin"},
            {"url": "https://example.org/gone", "status": 404}
        ]}"#,
    )
    .unwrap();

    // Off: nothing is answered from the folder.
    std::env::remove_var(REPLAY_ENV);
    assert!(replay("GET", "https://example.org/a.json").is_none());

    std::env::set_var(REPLAY_ENV, &dir);
    let (status, headers, body) = replay("GET", "https://example.org/a.json")
        .unwrap()
        .unwrap();
    assert_eq!((status, body.as_slice()), (200, &b"{\"ok\":1}"[..]));
    assert!(
        headers.iter().any(|(k, v)| k == "etag" && v == "\"e1\""),
        "{headers:?}"
    );
    // The same ETag sent back: 304, as GitHub answers.
    let (status, _, body) = replay_conditional("https://example.org/a.json", "\"e1\"")
        .unwrap()
        .unwrap();
    assert_eq!((status, body.len()), (304, 0));

    // The live transport: a body, a size, a refusal, an address not recorded.
    let mut net = UreqNet::new();
    assert_eq!(
        net.get("https://example.org/pic.bin", "t", 5).unwrap(),
        vec![1, 2, 3, 4, 5]
    );
    assert_eq!(
        net.content_length("https://example.org/pic.bin", "t", 5)
            .unwrap(),
        Some(5)
    );
    assert!(matches!(
        net.get("https://example.org/gone", "t", 5),
        Err(NetError::Status { code: 404, .. })
    ));
    assert!(matches!(
        net.get("https://github.com/never/recorded", "t", 5),
        Err(NetError::Transport { .. })
    ));
    std::env::remove_var(REPLAY_ENV);
    let _ = std::fs::remove_dir_all(&dir);
}
