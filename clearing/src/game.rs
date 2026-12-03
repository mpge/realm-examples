use crate::{meadow_map::*, trade};
use realm::{prelude::*, runtime::Builder};
use std::time::Duration;

pub(crate) struct WillowLog;
impl Item for WillowLog {
    fn key() -> &'static str {
        "clearing.ribbonwillow-log"
    }
    fn definition() -> ItemDefinition {
        ItemDefinition::new("Ribbonwillow log")
            .stackable(true)
            .tradeable(true)
    }
}
pub(crate) struct Ore;
impl Item for Ore {
    fn key() -> &'static str {
        "clearing.amber-ore"
    }
    fn definition() -> ItemDefinition {
        ItemDefinition::new("Amber ore")
            .stackable(true)
            .tradeable(true)
    }
}
pub(crate) struct Woodcutting;
impl Skill for Woodcutting {
    const NAME: &'static str = "woodcutting";
}
pub(crate) struct Mining;
impl Skill for Mining {
    const NAME: &'static str = "mining";
}

struct Roam {
    home: [f32; 2],
    next: Duration,
}

fn resource<S: Skill>(item: ItemId, xp: u64, seconds: u64) -> ResourceNode {
    let rules = ResourceNodeDefinition::new::<S>(
        1,
        ItemStack { item, quantity: 1 },
        xp,
        100,
        Duration::from_secs(seconds),
    )
    .expect("valid meadow resource");
    ResourceNode::new::<S>(rules).expect("matching skill")
}

fn plant(game: &mut Game) {
    trade::install(game);
    let logs = game
        .items
        .register::<WillowLog>()
        .expect("unique log definition");
    let ore = game.items.register::<Ore>().expect("unique ore definition");
    for &(kind, point) in PLANTING {
        let landmark = Landmark::fresh(kind);
        let pos = Position(point);
        let entity = match kind {
            Kind::Willow => game
                .world
                .spawn()
                .with(pos)
                .with(resource::<Woodcutting>(logs, 15, 4))
                .id(),
            Kind::Seam => game
                .world
                .spawn()
                .with(pos)
                .with(resource::<Mining>(ore, 18, 5))
                .id(),
            Kind::Goblin => {
                let goblin = Npc::spawn(
                    &mut game.world,
                    pos,
                    NpcDefinition::new("Reedcap goblin")
                        .health(landmark.remaining)
                        .attack(2)
                        .level(1)
                        .respawn_after(Duration::from_secs(8)),
                );
                game.world.insert(
                    goblin,
                    Roam {
                        home: point,
                        next: Duration::from_millis(game.rng.range(400..2600).into()),
                    },
                );
                goblin
            }
        };
        game.world.insert(entity, landmark);
    }
}

fn wander(game: &mut Game) {
    let mut destinations = Vec::new();
    for (entity, (roam, health)) in game.world.query::<(&mut Roam, &Health)>() {
        if health.0.is_alive() && game.time.elapsed >= roam.next {
            let point = roam
                .home
                .map(|v| v + game.rng.range(0..25) as f32 * 0.1 - 1.2);
            destinations.push((entity, MoveTarget(Position(point))));
            roam.next =
                game.time.elapsed + Duration::from_millis(game.rng.range(2000..5000).into());
        }
    }
    for (entity, target) in destinations {
        game.world.insert(entity, target);
    }
}

fn publish(game: &mut Game) {
    for (_, (node, mark)) in game.world.query::<(&ResourceNode, &mut Landmark)>() {
        mark.remaining = u32::from(node.instance().is_available(game.time.elapsed));
    }
    for (_, (hp, mark)) in game.world.query::<(&Health, &mut Landmark)>() {
        mark.remaining = hp.0.current();
    }
    for (_, (bag, skills, pack)) in game.world.query::<(&Inventory, &Skills, &mut Pack)>() {
        *pack = Pack {
            logs: bag.0.count(ItemId::of::<WillowLog>()),
            ore: bag.0.count(ItemId::of::<Ore>()),
            wood_level: skills.level::<Woodcutting>(),
            mine_level: skills.level::<Mining>(),
        };
    }
}

struct MeadowSystems;
impl Plugin<Game> for MeadowSystems {
    fn build(&self, builder: &mut Builder<Game>) {
        builder
            .scheduler()
            .add_system(Stage::PreUpdate, "goblin.wander", wander);
        builder
            .scheduler()
            .add_system(Stage::PostUpdate, "trade.expire", trade::expire);
        builder
            .scheduler()
            .add_system(Stage::Replicate, "meadow.publish", publish);
    }
}

fn walk(ctx: &mut ActionContext<'_>, pos: Position) -> ActionResult {
    let [x, y] = pos.0;
    if !(-HALF_WIDTH..=HALF_WIDTH).contains(&x) || !(-HALF_HEIGHT..=HALF_HEIGHT).contains(&y) {
        return Err(ActionError("Choose a spot inside the meadow.".into()));
    }
    ctx.game.world.insert(ctx.entity, MoveTarget(pos));
    Ok(())
}

/// Builds the planted meadow with gathering, roaming goblins, two-party barter and HUD replication.
pub fn meadow() -> GameServer {
    GameServer::new()
        .seed(913)
        .setup(plant)
        .plugin(MeadowSystems)
        .replicate::<Landmark>()
        .replicate::<Pack>()
        .replicate::<Offer>()
        .on_join(|game, _, e| {
            game.world.insert(e, Pack::default());
        })
        .on_leave(|game, _, e| trade::clear(game, e))
        .router(|routes| {
            routes.action("player.move", walk).guard(MustBeAlive);
            trade::routes(routes);
        })
}

#[cfg(test)]
mod tests;
