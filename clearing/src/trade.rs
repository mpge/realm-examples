use crate::{
    game::{Ore, WillowLog},
    meadow_map::{Goods, Offer, REACH},
};
use realm::{
    prelude::*,
    rules::{Party, Trade},
};
use std::time::Duration;

impl Goods {
    fn item(self) -> ItemId {
        match self {
            Self::Log => ItemId::of::<WillowLog>(),
            Self::Ore => ItemId::of::<Ore>(),
        }
    }
}

fn nearby(game: &Game, a: Entity, b: Entity) -> bool {
    let (Some(a), Some(b)) = (game.world.get::<Position>(a), game.world.get::<Position>(b)) else {
        return false;
    };
    let [ax, ay] = a.0;
    let [bx, by] = b.0;
    (ax - bx).hypot(ay - by) <= REACH
}

pub(crate) fn clear(game: &mut Game, player: Entity) {
    if let Some(offer) = game.world.remove::<Offer>(player) {
        let peer = if game.player_entity(offer.from) == Some(player) {
            offer.to
        } else {
            offer.from
        };
        if let Some(other) = game.player_entity(peer)
            && game.world.get::<Offer>(other) == Some(&offer)
        {
            game.world.remove::<Offer>(other);
        }
    }
}

pub(crate) fn expire(game: &mut Game) {
    let active: Vec<_> = game
        .world
        .query::<(&PlayerId, &Offer)>()
        .filter(|(_, (player, offer))| **player == offer.from)
        .map(|(e, (_, offer))| (e, *offer))
        .collect();
    for (e, offer) in active {
        if game.time.elapsed >= offer.expires
            || !game
                .player_entity(offer.to)
                .is_some_and(|peer| nearby(game, e, peer))
        {
            clear(game, e);
        }
    }
}

#[derive(Default)]
struct Tickets(u64);

fn propose(ctx: &mut ActionContext<'_>, (peer, give): (PlayerId, Goods)) -> ActionResult {
    let game = &mut *ctx.game;
    let other = game
        .player_entity(peer)
        .filter(|&e| e != ctx.entity && nearby(game, e, ctx.entity))
        .ok_or_else(|| ActionError("Choose another player within reach.".into()))?;
    if [ctx.entity, other]
        .iter()
        .any(|&e| game.world.get::<Offer>(e).is_some())
    {
        return Err(ActionError("Finish the open trade first.".into()));
    }
    if !game
        .world
        .get::<Inventory>(ctx.entity)
        .is_some_and(|bag| bag.0.count(give.item()) > 0)
    {
        return Err(ActionError("Your pack is missing the offered item.".into()));
    }
    let tickets = game
        .world
        .resource_mut::<Tickets>()
        .expect("trade counter installed");
    tickets.0 = tickets
        .0
        .checked_add(1)
        .ok_or_else(|| ActionError("Trade counter exhausted.".into()))?;
    let offer = Offer {
        ticket: tickets.0,
        from: ctx.player,
        to: peer,
        give,
        expires: game.time.elapsed + Duration::from_secs(20),
    };
    game.world.insert(ctx.entity, offer);
    game.world.insert(other, offer);
    Ok(())
}

fn respond(ctx: &mut ActionContext<'_>, (ticket, accept): (u64, bool)) -> ActionResult {
    let game = &mut *ctx.game;
    let offer = game
        .world
        .get::<Offer>(ctx.entity)
        .copied()
        .filter(|o| o.ticket == ticket)
        .ok_or_else(|| ActionError("That offer has closed.".into()))?;
    if !accept {
        clear(game, ctx.entity);
        return Ok(());
    }
    if offer.to != ctx.player {
        return Err(ActionError("Waiting for the other player.".into()));
    }
    let from = game
        .player_entity(offer.from)
        .filter(|&e| nearby(game, e, ctx.entity) && game.world.get::<Offer>(e) == Some(&offer));
    let Some(from) = from.filter(|_| game.time.elapsed < offer.expires) else {
        clear(game, ctx.entity);
        return Err(ActionError("Trade expired or partner out of reach.".into()));
    };
    // The sender approved these exact, immutable terms when issuing this ticket.
    let mut trade = Trade::new();
    let items = &game.items;
    let err = |e: realm::rules::TradeError| ActionError(e.to_string());
    trade
        .set_offer(Party::First, offer.give.item(), 1, items)
        .map_err(err)?;
    trade
        .set_offer(Party::Second, offer.give.other().item(), 1, items)
        .map_err(err)?;
    for party in [Party::First, Party::Second] {
        trade.accept(party, trade.revision()).map_err(err)?;
    }
    let mut sender = game
        .world
        .get::<Inventory>(from)
        .expect("joined player inventory")
        .clone();
    let receiver = game
        .world
        .get_mut::<Inventory>(ctx.entity)
        .expect("joined player inventory");
    trade
        .complete(&mut sender.0, &mut receiver.0, items)
        .map_err(err)?;
    game.world.insert(from, sender);
    clear(game, ctx.entity);
    Ok(())
}

pub(crate) fn install(game: &mut Game) {
    game.world.insert_resource(Tickets::default());
}

pub(crate) fn routes(routes: &mut GameRouter) {
    routes.action("trade.offer", propose).guard(MustBeAlive);
    routes.action("trade.reply", respond).guard(MustBeAlive);
}
