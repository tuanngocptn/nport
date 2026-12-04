use std::sync::mpsc;
use std::time::Duration;

use super::*;

fn exchange(url: &str) -> Exchange {
    Exchange {
        method: "GET".to_owned(),
        url: url.to_owned(),
        status: Some(200),
        ..Exchange::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn counts_every_request_and_forwards_only_once_the_name_is_known() {
    let (tx, rx) = mpsc::channel();
    let outbox = Outbox {
        tx,
        ctx: egui::Context::default(),
    };
    let (sink, name, served) = Sink::spawn(outbox);

    sink.record(exchange("/a"));
    sink.record(exchange("/b"));
    assert_eq!(served.load(Ordering::Relaxed), 2, "counted at record time");
    tokio::task::yield_now().await;
    assert!(
        rx.try_recv().is_err(),
        "forwarded before the name was known"
    );

    name.send("myapp".to_owned()).unwrap();
    let mut got = Vec::new();
    for _ in 0..2 {
        let msg = tokio::task::block_in_place(|| rx.recv_timeout(Duration::from_secs(5))).unwrap();
        let Msg::Exchange {
            subdomain,
            exchange,
        } = msg
        else {
            panic!("not an exchange: {msg:?}");
        };
        assert_eq!(subdomain, "myapp");
        got.push((exchange.id, exchange.url));
    }
    assert_eq!(got, vec![(1, "/a".to_owned()), (2, "/b".to_owned())]);
}

#[tokio::test]
async fn a_closed_window_still_counts() {
    let (tx, rx) = mpsc::channel();
    drop(rx);
    let (sink, name, served) = Sink::spawn(Outbox {
        tx,
        ctx: egui::Context::default(),
    });
    name.send("myapp".to_owned()).unwrap();
    sink.record(exchange("/a"));
    assert_eq!(served.load(Ordering::Relaxed), 1);
}
