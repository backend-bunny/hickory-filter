//! Forward zones in forward mode, in process: names in a zone go to its own
//! resolvers, excluded names and everything else to the upstreams, and the
//! filter still runs first.

use std::{net::Ipv4Addr, path::Path};

use hickory_filter::{config::Config, server::start};
use hickory_server::proto::{
    op::Message,
    rr::{RData, RecordType},
};

mod common;
use common::dns::{StubDns, ask_udp};

const UPSTREAM: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);
const ZONE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 2);

fn address(message: &Message) -> Option<Ipv4Addr> {
    message
        .answers
        .iter()
        .find_map(|record| match &record.data {
            RData::A(a) => Some(a.0),
            _ => None,
        })
}

#[tokio::test]
async fn names_go_to_their_zone_unless_excluded_or_blocked() {
    let upstream = StubDns::start(UPSTREAM).await;
    let zone = StubDns::start(ZONE).await;
    let config = Config::parse(
        Path::new("test.toml"),
        &format!(
            "listen = [\"127.0.0.1:0\"]\nupstreams = [\"{}\"]\nhttp = false\n\
             [[forward_zones]]\nzone = \"home.example\"\nupstreams = [\"{}\"]\n\
             exclude = [\"regex ^_acme-challenge\\\\.\"]\n\
             [filter]\nrules = [\"block domain ads.home.example\"]\n",
            upstream.addr, zone.addr
        ),
    )
    .expect("config");
    let running = start(&config).await.expect("start");
    let [addr] = running.addrs() else {
        panic!("{:?}", running.addrs())
    };

    for (name, expected) in [
        ("nas.home.example.", Some(ZONE)),
        ("home.example.", Some(ZONE)),
        ("_acme-challenge.nas.home.example.", Some(UPSTREAM)),
        ("www.example.", Some(UPSTREAM)),
        ("ads.home.example.", Some(Ipv4Addr::UNSPECIFIED)),
    ] {
        let answer = ask_udp(*addr, name, RecordType::A).await;
        assert_eq!(address(&answer), expected, "{name}");
    }
    assert_eq!(zone.asked(), ["nas.home.example.", "home.example."]);
    assert_eq!(
        upstream.asked(),
        ["_acme-challenge.nas.home.example.", "www.example."]
    );
    running
        .shutdown(hickory_filter::server::SHUTDOWN_GRACE)
        .await;
}
