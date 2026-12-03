//! Native meadow controls, HUD and offline screenshots.
mod art;
use crate::meadow_map::*;
use realm::{
    EntityKey, Position,
    client::ClientView,
    connection::{ClientEvent, GameConnection},
    network::PlayerId,
    render::{Camera2d, Frame, Input, KeyCode, MouseButton, Vec2, render_to_png},
};
use serde::Serialize;
use std::{collections::VecDeque, path::Path, time::Duration};

#[derive(Clone, Copy)]
enum Subject {
    Player(PlayerId),
    Site(Landmark),
}
#[derive(Clone, Copy)]
struct Actor {
    key: EntityKey,
    at: Vec2,
    subject: Subject,
}

impl Actor {
    fn hit(self, point: Vec2) -> bool {
        let (dy, radius) = match self.subject {
            Subject::Site(Landmark {
                kind: Kind::Willow,
                remaining: 1..,
            }) => (-0.8, 1.15),
            Subject::Site(Landmark {
                kind: Kind::Seam, ..
            }) => (-0.16, 0.8),
            _ => (-0.18, 0.55),
        };
        (self.at + Vec2::new(0., dy)).distance(point) <= radius
    }
}

struct Approach {
    key: EntityKey,
    destination: Vec2,
    since_move: Duration,
}

/// Window callbacks for exploring the authoritative game and bartering with nearby players.
#[derive(Default)]
pub struct MeadowView {
    camera: Camera2d,
    actors: Vec<Actor>,
    approach: Option<Approach>,
    partner: Option<PlayerId>,
    offer: Option<Offer>,
    pack: Option<Pack>,
    chat: Option<String>,
    messages: VecDeque<String>,
    size: [u32; 2],
}

impl MeadowView {
    fn message(&mut self, text: String) {
        if self.messages.len() >= 8 {
            self.messages.pop_front();
        }
        self.messages.push_back(text.replace(char::is_control, " "));
    }
    fn send(&mut self, conn: &GameConnection, route: &str, data: impl Serialize) -> bool {
        if let Err(e) = conn.action(route, data) {
            self.message(e.to_string());
            return false;
        }
        true
    }

    fn refresh(&mut self, conn: &GameConnection) {
        self.actors.clear();
        self.offer = None;
        self.pack = None;
        for (&key, state) in conn.entities() {
            let subject = if let Some(id) = state.player {
                if id == conn.player() {
                    self.pack = state.component::<Pack>().ok().flatten();
                    self.offer = state.component::<Offer>().ok().flatten();
                }
                Subject::Player(id)
            } else if let Ok(Some(site)) = state.component::<Landmark>() {
                Subject::Site(site)
            } else {
                continue;
            };
            let at = Vec2::from(conn.position(key).unwrap_or(state.position).0);
            self.actors.push(Actor { key, at, subject });
        }
        self.actors
            .sort_by(|a, b| a.at.y.total_cmp(&b.at.y).then(a.key.0.cmp(&b.key.0)));
        if let Some(id) = self.partner {
            let position = |player| {
                conn.entities()
                    .values()
                    .find(|s| s.player == Some(player))
                    .map(|s| Vec2::from(s.position.0))
            };
            if !position(id)
                .zip(position(conn.player()))
                .is_some_and(|(a, b)| a.distance(b) <= REACH)
            {
                self.partner = None;
            }
        }
    }

    fn click(&mut self, conn: &GameConnection, screen: Vec2) {
        if screen.y < art::HEADER || screen.y > self.size[1] as f32 - art::FOOTER {
            return;
        }
        let point = self.camera.screen_to_world(screen);
        let target = self
            .actors
            .iter()
            .rev()
            .find(|a| {
                !matches!(a.subject, Subject::Player(id) if id == conn.player()) && a.hit(point)
            })
            .copied();
        self.approach = None;
        self.partner = None;
        if let Some(actor) = target {
            if let Subject::Site(mark) = actor.subject
                && mark.remaining == 0
            {
                self.message("Recovering. Try another spot.".into());
                return;
            }
            let destination = Vec2::from(conn.entities()[&actor.key].position.0);
            if self.send(conn, "player.move", Position(destination.into())) {
                self.approach = Some(Approach {
                    key: actor.key,
                    destination,
                    since_move: Duration::ZERO,
                });
            }
        } else {
            let point = point.clamp(
                Vec2::new(-HALF_WIDTH, -HALF_HEIGHT),
                Vec2::new(HALF_WIDTH, HALF_HEIGHT),
            );
            self.send(conn, "player.move", Position(point.into()));
        }
    }

    fn arrive(&mut self, conn: &GameConnection, dt: Duration) {
        let Some(mut walk) = self.approach.take() else {
            return;
        };
        let Some(target) = conn.entities().get(&walk.key) else {
            return;
        };
        let Some(me) = conn
            .entities()
            .values()
            .find(|s| s.player == Some(conn.player()))
        else {
            return;
        };
        let dest = Vec2::from(target.position.0);
        if Vec2::from(me.position.0).distance(dest) <= REACH - 0.45 {
            if let Some(id) = target.player {
                self.partner = Some(id);
            } else {
                self.send(conn, "player.interact", walk.key);
            }
            return;
        }
        walk.since_move += dt;
        if walk.since_move >= Duration::from_millis(300) && dest.distance(walk.destination) > 0.4 {
            if !self.send(conn, "player.move", target.position) {
                return;
            }
            walk.destination = dest;
            walk.since_move = Duration::ZERO;
        }
        self.approach = Some(walk);
    }

    fn keys(&mut self, conn: &GameConnection, input: &Input) -> bool {
        if let Some(line) = &mut self.chat {
            if input.key_pressed(KeyCode::Escape) {
                self.chat = None;
                return true;
            }
            if input.key_pressed(KeyCode::Backspace) {
                line.pop();
            }
            for c in input.typed_text().chars().filter(|c| !c.is_control()) {
                if line.len() + c.len_utf8() <= 512 {
                    line.push(c);
                }
            }
            if input.key_pressed(KeyCode::Enter) {
                let line = self.chat.take().unwrap();
                if !line.trim().is_empty() {
                    self.send(conn, "chat.send", &line);
                }
            }
            return true;
        }
        if input.key_pressed(KeyCode::Enter) {
            self.chat = Some(String::new());
            return true;
        }
        if let Some(offer) = self.offer {
            if input.key_pressed(KeyCode::KeyN) {
                self.send(conn, "trade.reply", (offer.ticket, false));
            } else if input.key_pressed(KeyCode::KeyY) && offer.to == conn.player() {
                self.send(conn, "trade.reply", (offer.ticket, true));
            }
        } else if let Some(peer) = self.partner {
            if input.key_pressed(KeyCode::KeyL) {
                self.send(conn, "trade.offer", (peer, Goods::Log));
            }
            if input.key_pressed(KeyCode::KeyO) {
                self.send(conn, "trade.offer", (peer, Goods::Ore));
            }
        }
        false
    }

    fn hint(&self, me: PlayerId) -> String {
        if let Some(o) = self.offer {
            if o.to == me {
                return format!(
                    "Player {} offers 1 {} for your 1 {}   [Y] Accept  [N] Decline",
                    o.from.0,
                    o.give.label(),
                    o.give.other().label()
                );
            }
            return format!(
                "Offered player {} your {} for {}   [N] Cancel",
                o.to.0,
                o.give.label(),
                o.give.other().label()
            );
        }
        if let Some(peer) = self.partner {
            return format!(
                "Trade with player {}   [L] Give log for ore   [O] Give ore for log",
                peer.0
            );
        }
        "Click to walk, chop willows, mine seams, fight goblins or trade with players.".into()
    }

    fn paint(&mut self, me: PlayerId, frame: &mut Frame) {
        self.size = frame.size();
        self.camera = art::camera(self.size);
        art::landscape(frame, &self.camera);
        for actor in &self.actors {
            art::actor(frame, *actor, me);
        }
        art::hud(frame, self, me);
    }
}

impl ClientView for MeadowView {
    fn update(
        &mut self,
        conn: &GameConnection,
        input: &Input,
        dt: Duration,
        events: &[ClientEvent],
    ) {
        for e in events {
            match e {
                ClientEvent::Error(e) => self.message(e.clone()),
                ClientEvent::Chat(id, text) => self.message(format!("Player {} > {}", id.0, text)),
                ClientEvent::Snapshot(_) => {}
            }
        }
        self.refresh(conn);
        if !self.keys(conn, input) {
            for click in input.clicks() {
                if click.button == MouseButton::Left
                    && let Some(p) = click.position
                {
                    self.click(conn, p);
                }
            }
        }
        self.arrive(conn, dt);
    }
    fn draw(&mut self, conn: &GameConnection, frame: &mut Frame) {
        self.paint(conn.player(), frame);
    }
}

/// Renders the shared starting map and a new character's HUD through the window's drawing path.
pub fn screenshot(path: impl AsRef<Path>) -> Result<(), realm::render::Error> {
    let me = PlayerId(1);
    let mut view = MeadowView {
        pack: Some(Pack::default()),
        ..Default::default()
    };
    view.actors
        .extend(PLANTING.iter().enumerate().map(|(i, &(kind, at))| Actor {
            key: EntityKey(i as u64),
            at: at.into(),
            subject: Subject::Site(Landmark::fresh(kind)),
        }));
    view.actors.push(Actor {
        key: EntityKey(PLANTING.len() as u64),
        at: Vec2::ZERO,
        subject: Subject::Player(me),
    });
    view.actors.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    render_to_png(1000, 700, |frame| view.paint(me, frame), path)
}
