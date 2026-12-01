use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type Position = [f64; 3];
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    #[serde(rename = "ID", alias = "iD", alias = "id")]
    pub id: i64,
    #[serde(rename = "Life", alias = "life")]
    pub life: i64,
    #[serde(rename = "HP", alias = "hP", alias = "hp")]
    pub hp: i64,
    #[serde(rename = "Armor", alias = "armor")]
    pub armor: i64,
    #[serde(rename = "Clip", alias = "clip")]
    pub clip: i64,
    #[serde(rename = "Reserve", alias = "reserve")]
    pub reserve: i64,
    #[serde(rename = "Account", alias = "account")]
    pub account: String,
    #[serde(rename = "Team", alias = "team")]
    pub team: String,
    #[serde(rename = "Name", alias = "name")]
    pub name: String,
    #[serde(rename = "Weapon", alias = "weapon")]
    pub weapon: String,
    #[serde(rename = "Task", alias = "task")]
    pub task: String,
    #[serde(rename = "Alive", alias = "alive")]
    pub alive: bool,
    #[serde(rename = "Bot", alias = "bot")]
    pub bot: bool,
    #[serde(rename = "Keeper", alias = "keeper")]
    pub keeper: bool,
    #[serde(rename = "Admin", alias = "admin")]
    pub admin: bool,
    #[serde(rename = "Owner", alias = "owner")]
    pub owner: bool,
    #[serde(rename = "Defusing", alias = "defusing")]
    pub defusing: bool,
    #[serde(rename = "Protected", alias = "protected")]
    pub protected: bool,
    #[serde(rename = "Position", alias = "position")]
    pub position: Position,
    #[serde(
        rename = "Inventory",
        alias = "inventory",
        deserialize_with = "null_default"
    )]
    pub inventory: Vec<String>,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Spawn {
    #[serde(rename = "Team", alias = "team")]
    pub team: String,
    #[serde(rename = "Position", alias = "position")]
    pub position: Position,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    #[serde(rename = "Day", alias = "day")]
    pub day: String,
    #[serde(rename = "Seq", alias = "seq")]
    pub seq: i64,
    #[serde(rename = "Time", alias = "time")]
    pub time: f64,
    #[serde(rename = "Kind", alias = "kind")]
    pub kind: String,
    #[serde(rename = "Map", alias = "map")]
    pub map: String,
    #[serde(rename = "Command", alias = "command")]
    pub command: String,
    #[serde(rename = "Text", alias = "text")]
    pub text: String,
    #[serde(rename = "Weapon", alias = "weapon")]
    pub weapon: String,
    #[serde(rename = "Entity", alias = "entity")]
    pub entity: String,
    #[serde(rename = "Winner", alias = "winner")]
    pub winner: String,
    #[serde(rename = "Round", alias = "round")]
    pub round: i64,
    #[serde(rename = "Actor", alias = "actor")]
    pub actor: i64,
    #[serde(rename = "Other", alias = "other")]
    pub other: i64,
    #[serde(rename = "Damage", alias = "damage")]
    pub damage: i64,
    #[serde(rename = "Capacity", alias = "capacity")]
    pub capacity: i64,
    #[serde(
        rename = "Players",
        alias = "players",
        deserialize_with = "null_default"
    )]
    pub players: Vec<Player>,
    #[serde(rename = "Position", alias = "position")]
    pub position: Position,
    #[serde(rename = "Spawns", alias = "spawns", deserialize_with = "null_default")]
    pub spawns: Vec<Spawn>,
    #[serde(rename = "Visible", alias = "visible")]
    pub visible: bool,
    #[serde(rename = "Grounded", alias = "grounded")]
    pub grounded: bool,
    #[serde(rename = "Speed", alias = "speed")]
    pub speed: f64,
    #[serde(rename = "YawDelta", alias = "yawDelta", alias = "yawdelta")]
    pub yaw_delta: f64,
    #[serde(rename = "Seconds", alias = "seconds")]
    pub seconds: f64,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(rename = "NoEconomy", alias = "noEconomy", alias = "noeconomy")]
    pub no_economy: bool,
    #[serde(
        rename = "SpawnSuppressed",
        alias = "spawnSuppressed",
        alias = "spawnsuppressed"
    )]
    pub spawn_suppressed: bool,
    #[serde(
        rename = "InstantKnife",
        alias = "instantKnife",
        alias = "instantknife"
    )]
    pub instant_knife: bool,
    #[serde(
        rename = "SessionProfiles",
        alias = "sessionProfiles",
        alias = "sessionprofiles"
    )]
    pub session_profiles: bool,
    #[serde(rename = "Only", alias = "only", deserialize_with = "null_default")]
    pub only: Vec<String>,
    #[serde(
        rename = "Disabled",
        alias = "disabled",
        deserialize_with = "null_default"
    )]
    pub disabled: Vec<String>,
    #[serde(
        rename = "Enabled",
        alias = "enabled",
        deserialize_with = "null_default"
    )]
    pub enabled: Vec<String>,
    #[serde(rename = "TeamSize", alias = "teamSize", alias = "teamsize")]
    pub team_size: i64,
    #[serde(rename = "Invite", alias = "invite")]
    pub invite: String,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    #[serde(rename = "BotDelta", alias = "botDelta", alias = "botdelta")]
    pub bot_delta: f64,
    #[serde(rename = "BotDay", alias = "botDay", alias = "botday")]
    pub bot_day: String,
    #[serde(rename = "RatedRounds", alias = "ratedRounds", alias = "ratedrounds")]
    pub rated_rounds: i64,
    #[serde(rename = "Rating", alias = "rating")]
    pub rating: f64,
    #[serde(rename = "RD", alias = "rD", alias = "rd")]
    pub rd: f64,
    #[serde(rename = "Played", alias = "played")]
    pub played: f64,
    #[serde(rename = "Kills", alias = "kills")]
    pub kills: i64,
    #[serde(rename = "Defuses", alias = "defuses")]
    pub defuses: i64,
    #[serde(rename = "Rescues", alias = "rescues")]
    pub rescues: i64,
    #[serde(
        rename = "Weapons",
        alias = "weapons",
        deserialize_with = "null_default"
    )]
    pub weapons: BTreeMap<String, i64>,
    #[serde(rename = "SilencerOff", alias = "silencerOff", alias = "silenceroff")]
    pub silencer_off: bool,
    #[serde(rename = "Title", alias = "title")]
    pub title: String,
    #[serde(rename = "Loadout", alias = "loadout")]
    pub loadout: String,
}
#[derive(Default)]
pub struct Personal {
    pub offscreen: i64,
    pub account: String,
    pub rated: bool,
    pub last_seen: i64,
    pub seen_at: f64,
    pub acquired: f64,
    pub inbox_until: f64,
    pub seen_position: Position,
    pub party_after: f64,
    pub life: i64,
    pub activity: f64,
    pub hurt: f64,
    pub healed: f64,
    pub camp_since: f64,
    pub connected: f64,
    pub due: f64,
    pub origin: Position,
    pub camped: bool,
    pub warned: bool,
    pub acted: bool,
    pub voted: bool,
    pub invalid: i64,
    pub fast: i64,
    pub snaps: i64,
    pub hops: i64,
}

fn null_default<'de, D: serde::Deserializer<'de>, T: Deserialize<'de> + Default>(
    d: D,
) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}
