use super::*;
use realm::{MemoryPlayerStore, testing::TestPlayer};

fn site(game: &TestGame, kind: Kind) -> Entity {
    game.with_game(|g| {
        g.world
            .query::<&Landmark>()
            .find(|(_, m)| m.kind == kind)
            .unwrap()
            .0
    })
}
fn pack(game: &TestGame, player: &TestPlayer) -> Pack {
    game.with_game(|g| *g.world.get::<Pack>(player.entity()).unwrap())
}
fn offer(game: &TestGame, player: &TestPlayer) -> Option<Offer> {
    game.with_game(|g| g.world.get::<Offer>(player.entity()).copied())
}
fn pending(game: &TestGame, player: &TestPlayer) -> u64 {
    offer(game, player).unwrap().ticket
}

#[test]
fn willows_give_logs_and_woodcutting_levels_after_regrowth() {
    let mut game = TestGame::with_server(meadow());
    let player = game.player().spawn();
    let willow = site(&game, Kind::Willow);
    assert!(player.interact(willow).is_err());
    player.move_near(willow);
    player.interact(willow).unwrap();
    assert!(player.interact(willow).is_err());
    game.advance_ticks(1);
    assert_eq!(pack(&game, &player).wood_level, 1);
    game.with_game(|g| assert_eq!(g.world.get::<Landmark>(willow).unwrap().remaining, 0));
    game.advance_ticks(79);
    player.interact(willow).unwrap();
    game.advance_ticks(1);
    player.assert_has_item::<WillowLog>(2);
    assert_eq!(pack(&game, &player).wood_level, 2);
    game.with_game(|g| {
        assert_eq!(
            g.world
                .get::<Skills>(player.entity())
                .unwrap()
                .xp::<Woodcutting>(),
            30
        )
    });
}

#[test]
fn mining_progress_and_position_survive_a_new_game() {
    let store = MemoryPlayerStore::default();
    let mut game = TestGame::with_server(meadow().player_store(store.clone()));
    let player = game.player().spawn();
    let rock = site(&game, Kind::Seam);
    player.move_near(rock);
    player.interact(rock).unwrap();
    game.advance_ticks(100);
    player.interact(rock).unwrap();
    let pos = game.with_game(|g| *g.world.get::<Position>(rock).unwrap());
    game.disconnect(player.id()).unwrap();
    drop(game);
    let game = TestGame::with_server(meadow().player_store(store));
    let restored = game.reconnect(player.id()).unwrap();
    game.advance_ticks(1);
    restored.assert_has_item::<Ore>(2);
    let bag = pack(&game, &restored);
    assert_eq!(
        (bag.ore, bag.logs, bag.mine_level, bag.wood_level),
        (2, 0, 2, 1)
    );
    game.with_game(|g| assert_eq!(g.world.get::<Position>(restored.entity()), Some(&pos)));
}

#[test]
fn wandering_goblins_can_be_fought_and_respawn() {
    let mut game = TestGame::with_server(meadow());
    let player = game.player().spawn();
    let goblin = site(&game, Kind::Goblin);
    let home = game.with_game(|g| *g.world.get::<Position>(goblin).unwrap());
    game.advance_ticks(55);
    game.with_game(|g| assert_ne!(g.world.get::<Position>(goblin), Some(&home)));
    assert!(player.interact(goblin).is_err());
    player.move_near(goblin);
    for _ in 0..64 {
        if game.with_game(|g| !g.world.get::<Health>(goblin).unwrap().0.is_alive()) {
            break;
        }
        player.interact(goblin).unwrap();
    }
    assert!(player.interact(goblin).is_err());
    game.advance_ticks(159);
    game.with_game(|g| assert_eq!(g.world.get::<Landmark>(goblin).unwrap().remaining, 0));
    game.advance_ticks(1);
    game.with_game(|g| {
        assert_eq!(g.world.get::<Position>(goblin), Some(&home));
        assert_eq!(g.world.get::<Landmark>(goblin).unwrap().remaining, 6);
    });
}

#[test]
fn barter_requires_current_terms_and_two_distinct_players_then_settles_once() {
    let mut game = TestGame::with_server(meadow());
    let a = game.player().give::<WillowLog>(1).spawn();
    let b = game.player().give::<Ore>(1).spawn();
    assert!(a.action("trade.offer", (a.id(), Goods::Log)).is_err());
    a.action("trade.offer", (b.id(), Goods::Log)).unwrap();
    let old = pending(&game, &b);
    assert!(a.action("trade.reply", (old, true)).is_err());
    b.action("trade.reply", (old, false)).unwrap();
    a.action("trade.offer", (b.id(), Goods::Log)).unwrap();
    let ticket = pending(&game, &b);
    assert!(b.action("trade.reply", (old, true)).is_err());
    b.action("trade.reply", (ticket, true)).unwrap();
    assert!(b.action("trade.reply", (ticket, true)).is_err());
    game.advance_ticks(1);
    let (left, right) = (pack(&game, &a), pack(&game, &b));
    assert_eq!((left.logs, left.ore, right.logs, right.ore), (0, 1, 1, 0));
}

#[test]
fn barter_checks_inventory_distance_timeout_and_disconnect() {
    let mut game = TestGame::with_server(meadow());
    let a = game.player().give::<Ore>(1).spawn();
    let b = game.player().spawn();
    let tree = site(&game, Kind::Willow);
    a.action("trade.offer", (b.id(), Goods::Ore)).unwrap();
    let ticket = pending(&game, &b);
    assert!(b.action("trade.reply", (ticket, true)).is_err());
    game.advance_ticks(1);
    assert_eq!(pack(&game, &a).ore, 1);
    assert_eq!(pack(&game, &b).ore, 0);
    b.move_near(tree);
    assert!(b.action("trade.reply", (ticket, true)).is_err());
    assert!(offer(&game, &a).is_none());
    assert!(a.action("trade.offer", (b.id(), Goods::Ore)).is_err());
    a.move_near(tree);
    a.action("trade.offer", (b.id(), Goods::Ore)).unwrap();
    game.advance_ticks(400);
    assert!(offer(&game, &b).is_none());
    a.action("trade.offer", (b.id(), Goods::Ore)).unwrap();
    game.disconnect(b.id()).unwrap();
    assert!(offer(&game, &a).is_none());
}

#[test]
fn walking_rejects_invalid_destinations_without_replacing_the_current_path() {
    let mut game = TestGame::with_server(meadow());
    let player = game.player().spawn();
    let target = Position([-1., 0.5]);
    player.action("player.move", target).unwrap();
    for bad in [[f32::NAN, 0.], [0., HALF_HEIGHT + 1.]] {
        assert!(player.action("player.move", Position(bad)).is_err());
    }
    game.advance_ticks(10);
    game.with_game(|g| assert_eq!(g.world.get::<Position>(player.entity()), Some(&target)));
}
