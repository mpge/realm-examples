//! Two named accounts log in through the app, meet on a real socket and save to SQLite.
#![cfg(feature = "server")]
use app::{Goods, Kind, Landmark, Offer, Pack};
use laravel::{config::database::ConnectionConfig, db, testing::prelude::*};
use realm::{
    EntityState, Position,
    connection::{ClientEvent, GameConnection},
    integration::{DatabasePlayerStore, TokenAuthenticator},
    network::PlayerId,
};
use serde_json::json;
use std::time::Duration;

fn application() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("BCRYPT_ROUNDS", "4")])
        .with_config(|config, _| {
            let mut db = ConnectionConfig::new("sqlite::memory:");
            db.max_connections = 1;
            config.database.default = "test".into();
            config.database.add_connection("test", db);
        })
        .create()
}

async fn account(app: &Application, name: &str) -> String {
    app.command("player:create")
        .expects_question("Player name", name)
        .expects_password("Password", "summer-mist")
        .await
        .assert_successful();
    let response = app
        .post("/realm/token")
        .json(json!({"email":name,"password":"summer-mist"}))
        .await;
    response.assert_ok();
    response.json()["token"].as_str().unwrap().to_owned()
}

async fn observe(
    client: &mut GameConnection,
    matches: impl Fn(&GameConnection, &ClientEvent) -> bool,
) {
    tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            let event = client.next_event().await.unwrap();
            if let ClientEvent::Error(message) = &event {
                panic!("server rejected action: {message}");
            }
            if matches(client, &event) {
                break;
            }
        }
    })
    .await
    .expect("timed out waiting for the game");
}

#[laravel::test(app = application)]
async fn two_named_players_gather_chat_trade_and_save_their_progress(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    let alder = account(&app, "Alder").await;
    let fern = account(&app, "Fern").await;
    app.post("/realm/token")
        .json(json!({"email":"Fern","password":"wrong"}))
        .await
        .assert_status(401);
    let db = db::default_connection()?;
    let store = || DatabasePlayerStore::new(db.clone(), tokio::runtime::Handle::current());
    let keys = laravel::resolve::<TokenAuthenticator>().await?;
    let mut server = app::meadow()
        .player_store(store())
        .listen(("127.0.0.1", 0), (*keys).clone())
        .await
        .unwrap();
    let url = format!("ws://{}", server.local_addr());
    let mut a = GameConnection::connect(&url, alder).await.unwrap();
    let mut b = GameConnection::connect(&url, fern).await.unwrap();
    let (first, second) = (a.player(), b.player());
    assert_ne!(first, second);
    tokio::join!(harvest(&mut a, Kind::Willow), harvest(&mut b, Kind::Seam));
    a.action("chat.send", "I found ribbonwillow").unwrap();
    observe(&mut b, |_, e| {
        *e == ClientEvent::Chat(first, "I found ribbonwillow".into())
    })
    .await;
    let meeting = Position([0., 0.5]);
    a.action("player.move", meeting).unwrap();
    b.action("player.move", meeting).unwrap();
    let arrived = |c: &GameConnection, _: &ClientEvent| {
        [first, second]
            .iter()
            .all(|&id| character(c, id).is_some_and(|s| s.position == meeting))
    };
    tokio::join!(observe(&mut a, arrived), observe(&mut b, arrived));
    a.action("trade.offer", (second, Goods::Log)).unwrap();
    observe(&mut b, |c, _| {
        character(c, second)
            .unwrap()
            .component::<Offer>()
            .unwrap()
            .is_some()
    })
    .await;
    let offer = character(&b, second)
        .unwrap()
        .component::<Offer>()
        .unwrap()
        .unwrap();
    assert_eq!(
        (offer.from, offer.to, offer.give),
        (first, second, Goods::Log)
    );
    b.action("trade.reply", (offer.ticket, true)).unwrap();
    let settled = |c: &GameConnection, _: &ClientEvent| {
        [(first, 0, 1), (second, 1, 0)]
            .iter()
            .all(|&(id, logs, ore)| {
                character(c, id)
                    .and_then(|s| s.component::<Pack>().unwrap())
                    .is_some_and(|p| (p.logs, p.ore) == (logs, ore))
            })
    };
    tokio::join!(observe(&mut a, settled), observe(&mut b, settled));
    server.request_stop();
    server.wait().await.unwrap();
    let left = store().read(first).await.unwrap().unwrap();
    let right = store().read(second).await.unwrap().unwrap();
    assert_eq!((left.position, right.position), (meeting, meeting));
    assert_eq!(
        (left.skills["woodcutting"], right.skills["mining"]),
        (15, 18)
    );
    for bag in [&left.inventory, &right.inventory] {
        assert_eq!(bag.stacks.len(), 1);
        assert_eq!(bag.stacks[0].1, 1);
    }
    assert_ne!(left.inventory.stacks[0].0, right.inventory.stacks[0].0);
    Ok(())
}

fn character(client: &GameConnection, id: PlayerId) -> Option<&EntityState> {
    client.entities().values().find(|s| s.player == Some(id))
}

async fn harvest(client: &mut GameConnection, kind: Kind) {
    observe(client, |c, _| character(c, c.player()).is_some()).await;
    let (&key, site) = client
        .entities()
        .iter()
        .filter(|(_, s)| {
            s.component::<Landmark>()
                .unwrap()
                .is_some_and(|m| m.kind == kind)
        })
        .min_by(|(_, a), (_, b)| {
            let distance = |p: Position| p.0[0].hypot(p.0[1]);
            distance(a.position).total_cmp(&distance(b.position))
        })
        .unwrap();
    let pos = site.position;
    client.action("player.move", pos).unwrap();
    observe(client, |c, _| {
        character(c, c.player()).unwrap().position == pos
    })
    .await;
    client.action("player.interact", key).unwrap();
    observe(client, |c, _| {
        c.entities()[&key]
            .component::<Landmark>()
            .unwrap()
            .unwrap()
            .remaining
            == 0
            && character(c, c.player())
                .unwrap()
                .component::<Pack>()
                .unwrap()
                .is_some_and(|p| p.logs + p.ore == 1)
    })
    .await;
}
