//! The map editor: draws terrains and heights with the mouse, makes whole maps, or makes a part of
//! one again. Every change is written at once in the folder of the player.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui_widgets::{
    Activate, Slider, SliderOrientation, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick,
    ValueChange, observe,
};
use lisiere_rules::battle::Battle;
use lisiere_rules::data::{Drawing, Landscape, Terrain, Text as Words, World};
use lisiere_rules::generator::{self, Kind, LARGEST_SHARE, Recipe};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{HIGHEST, Map, parse_position};

use crate::draft::Draft;
use crate::lang::Say;
use crate::layout::{centre, hex_at, outline};
use crate::menu::{Menu, Request, said, seed};
use crate::play::{News, Tone};
use crate::store::{OWN, Store, own_key};
use crate::ui::{EARTH, FADED, INK, LINE, Opened, Pen, RED, TAKEN, column, grid, row, sheet, spread};
use crate::view::Pointed;
use crate::{Editing, Game, board, ground, texts};

/// The place of the edited map among those of the game.
pub const KEY: &str = "éditeur";
/// How many changes can be taken back.
const UNDONE: usize = 50;
/// Hexagons painted one by one before the whole map is painted again, to free the memory.
const PATCHES: usize = 60;
/// Sizes offered here: columns, then rows.
const SIZES: [(usize, usize); 2] = [(10, 200), (10, 200)];
/// Longest name of a map, or of a scenario.
pub const NAME: usize = 40;
/// Most roads and largest share offered here.
const ROADS: usize = 6;
const SHARE: usize = 90;
/// Width of the pictures of the tools, in pixels, and what they show of the board.
const SAMPLE: f32 = 160.0;
const SEEN: Vec2 = Vec2::new(132.0, 78.0);
/// Width of the handle of a slider.
const HANDLE: f32 = 10.0;

/// What the panel offers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Draw,
    Make,
    Again,
}

/// What the mouse puts down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Brush {
    /// The key of a terrain.
    Terrain(String),
    Height(u8),
}

/// A number of the recipe that the player sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dial {
    Width,
    Height,
    Woods,
    Fields,
    Houses,
    Rocks,
    Sand,
    Sea,
    Hills,
    Roads,
}

impl Dial {
    const SIZE: [Self; 2] = [Self::Width, Self::Height];
    /// Those that share the map between them.
    const SHARES: [Self; 6] = [
        Self::Woods,
        Self::Fields,
        Self::Houses,
        Self::Rocks,
        Self::Sand,
        Self::Sea,
    ];
    const CONTENT: [Self; 8] = [
        Self::Woods,
        Self::Fields,
        Self::Houses,
        Self::Rocks,
        Self::Sand,
        Self::Sea,
        Self::Hills,
        Self::Roads,
    ];

    pub fn value(self, recipe: &Recipe) -> usize {
        match self {
            Self::Width => recipe.width,
            Self::Height => recipe.height,
            Self::Woods => recipe.woods.into(),
            Self::Fields => recipe.fields.into(),
            Self::Houses => recipe.houses.into(),
            Self::Rocks => recipe.rocks.into(),
            Self::Sand => recipe.sand.into(),
            Self::Sea => recipe.sea.into(),
            Self::Hills => recipe.hills.into(),
            Self::Roads => recipe.roads.into(),
        }
    }

    /// The least, the most, and the step between two values.
    const fn range(self) -> (usize, usize, usize) {
        match self {
            Self::Width => (SIZES[0].0, SIZES[0].1, 2),
            Self::Height => (SIZES[1].0, SIZES[1].1, 2),
            Self::Roads => (0, ROADS, 1),
            _ => (0, SHARE, 5),
        }
    }

    /// Sets the nearest possible value.
    fn set(self, recipe: &mut Recipe, value: f32) {
        let (least, most, step) = self.range();
        let value = (value / step as f32).round().max(0.0) as usize * step;
        self.put(recipe, value.clamp(least, most));
    }

    fn put(self, recipe: &mut Recipe, value: usize) {
        let share = u8::try_from(value).unwrap_or(u8::MAX);
        match self {
            Self::Width => recipe.width = value,
            Self::Height => recipe.height = value,
            Self::Woods => recipe.woods = share,
            Self::Fields => recipe.fields = share,
            Self::Houses => recipe.houses = share,
            Self::Rocks => recipe.rocks = share,
            Self::Sand => recipe.sand = share,
            Self::Sea => recipe.sea = share,
            Self::Hills => recipe.hills = share,
            Self::Roads => recipe.roads = share,
        }
    }

    /// Takes from the largest other shares what is too much for a single map.
    fn make_room(self, recipe: &mut Recipe) {
        let total: usize = Self::SHARES.iter().map(|dial| dial.value(recipe)).sum();
        for _ in LARGEST_SHARE as usize..total {
            let others = Self::SHARES.into_iter().filter(|dial| *dial != self);
            let Some(largest) = others.max_by_key(|dial| dial.value(recipe)) else {
                return;
            };
            let less = largest.value(recipe).saturating_sub(1);
            largest.put(recipe, less);
        }
    }

    /// Where a value stands between the least and the most, in percent.
    fn place(self, value: usize) -> f32 {
        let (least, most, _) = self.range();
        100.0 * value.saturating_sub(least) as f32 / (most - least) as f32
    }
}

/// The map being edited, and the tools.
#[derive(Debug, Resource)]
pub struct Editor {
    pub tab: Tab,
    pub brush: Brush,
    /// Only the terrains found there are offered, or all of them.
    pub landscape: Option<Landscape>,
    /// Whether the brush also covers the hexagons around.
    pub wide: bool,
    pub kind: Kind,
    pub recipe: Recipe,
    /// The part to make again.
    pub area: HashSet<Hex>,
    /// The name being typed.
    pub naming: Option<String>,
    /// The maps before each change, the last one at the end.
    past: Vec<Map>,
    /// Its file, once it has been written.
    file: Option<PathBuf>,
    /// Whether the player has drawn on it: another whole map then goes into another file.
    drawn: bool,
    /// The recipe has changed: the map follows once the mouse is released.
    changed: bool,
    /// The slider that the player has just moved.
    moved: Option<Dial>,
    /// Something is not written yet.
    unsaved: bool,
    /// The last hexagon of the stroke under way.
    stroke: Option<Hex>,
    /// Whether the stroke takes hexagons out of the area.
    erasing: bool,
    patches: usize,
}

impl Default for Editor {
    fn default() -> Self {
        let kind = Kind::default();
        Self {
            tab: Tab::Draw,
            brush: Brush::Height(1),
            landscape: None,
            wide: false,
            kind,
            recipe: Recipe::new(kind, 30, 20, 1),
            area: HashSet::new(),
            naming: None,
            past: Vec::new(),
            file: None,
            drawn: false,
            changed: false,
            moved: None,
            unsaved: false,
            stroke: None,
            erasing: false,
            patches: 0,
        }
    }
}

/// Where a map to edit comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    New,
    /// One of the player's.
    File(PathBuf),
    /// A copy of one of the game's.
    Game(String),
}

impl Editor {
    /// Opens a map in the place of the battle.
    ///
    /// # Errors
    /// What to tell the player.
    pub fn open(&mut self, game: &mut Game, store: &Store, source: &Source) -> Result<(), String> {
        let mut fresh = Self::default();
        let map = match source {
            Source::New => {
                fresh.recipe.seed = seed();
                let name = store.new_map_name(&game.data, texts::MY_MAP.say());
                let name = Words::new(name);
                fresh.unsaved = true;
                fresh.tab = Tab::Make;
                generator::generate(name, &fresh.recipe, &game.data.terrains)
                    .map_err(|trouble| texts::trouble(&trouble))?
            }
            Source::File(path) => {
                fresh.file = Some(path.clone());
                fresh.drawn = true;
                store.read_map(&game.data, path)?
            }
            Source::Game(key) => {
                let mut map = game.data.maps.get(key).ok_or(texts::NO_MAP.say())?.clone();
                map.name = Words::new(store.new_map_name(&game.data, map.name.say()));
                fresh.drawn = true;
                fresh.unsaved = true;
                map
            }
        };
        if let Some(open) = game
            .data
            .terrains
            .iter()
            .find(|(_, terrain)| terrain.drawing.is_none())
        {
            fresh.brush = Brush::Terrain(open.0.clone());
        }
        (fresh.recipe.width, fresh.recipe.height) = map.size();
        *self = fresh;
        show(game, map);
        self.write(game, store);
        Ok(())
    }

    /// Keeps the map as it is before a change.
    fn remember(&mut self, map: &Map) {
        if self.past.len() == UNDONE {
            self.past.remove(0);
        }
        self.past.push(map.clone());
    }

    /// The key of the map among those of the player, once it has been written.
    fn key(&self) -> Option<String> {
        self.file.as_deref().map(own_key)
    }

    /// Whether this file is the one being edited.
    pub fn holds(&self, path: &Path) -> bool {
        self.file.as_deref() == Some(path)
    }

    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Takes the last change back.
    fn undo(&mut self, game: &mut Game) {
        if let Some(map) = self.past.pop() {
            self.unsaved = true;
            put(game, map);
        }
    }

    /// Turns the country dry, or green again.
    fn dry(&mut self, game: &mut Game) {
        let mut map = game.map().clone();
        map.arid = !map.arid;
        self.remember(game.map());
        self.unsaved = true;
        put(game, map);
    }

    /// Takes the map to the next world, or back to the Earth.
    fn travel(&mut self, game: &mut Game) {
        let mut map = game.map().clone();
        map.world = match map.world {
            None => World::ALL.first().copied(),
            Some(world) => World::ALL
                .iter()
                .skip_while(|other| **other != world)
                .nth(1)
                .copied(),
        };
        self.remember(game.map());
        self.unsaved = true;
        put(game, map);
    }

    /// Gives the map the name that has been typed.
    fn name(&mut self, game: &mut Game) {
        let name = self.naming.take().unwrap_or_default().trim().to_owned();
        if !name.is_empty() && name != game.map().name.say() {
            self.unsaved = true;
            game.scenario.name = Words::new(name.clone());
            if let Some(map) = game.data.maps.get_mut(KEY) {
                map.name = Words::new(name);
            }
        }
    }

    /// Makes a whole map with the present recipe. What the player has drawn stays in its own file.
    fn make(&mut self, game: &mut Game, store: &Store) {
        let mut name = game.map().name.clone();
        if self.drawn {
            name = Words::new(store.new_map_name(&game.data, texts::MY_MAP.say()));
        }
        match generator::generate(name, &self.recipe, &game.data.terrains) {
            Ok(mut map) => {
                map.arid = game.map().arid;
                map.world = game.map().world;
                self.remember(game.map());
                if self.drawn {
                    // The old one is written, and can be opened again: nothing to take back here.
                    self.past.clear();
                    self.file = None;
                }
                self.drawn = false;
                self.unsaved = true;
                self.area.clear();
                put(game, map);
                game.news.clear();
            }
            Err(trouble) => tell(game, texts::trouble(&trouble), false),
        }
    }

    /// Makes the chosen part again.
    fn again(&mut self, game: &mut Game) {
        self.recipe.seed = seed();
        match generator::redraw(game.map(), &self.area, &self.recipe, &game.data.terrains) {
            Ok(map) => {
                self.remember(game.map());
                self.unsaved = true;
                put(game, map);
                game.news.clear();
            }
            Err(trouble) => tell(game, texts::trouble(&trouble), false),
        }
    }

    /// Writes the map if it has changed.
    fn write(&mut self, game: &mut Game, store: &Store) -> bool {
        if !std::mem::take(&mut self.unsaved) {
            return self.file.is_some();
        }
        if store.0.is_none() {
            tell(game, texts::NOT_KEPT.say().into(), false);
            return false;
        }
        let text = game.map().to_file(&game.data.terrains);
        match store.keep_map(self.file.as_deref(), &text) {
            Ok(path) => self.file = Some(path),
            Err(error) => {
                tell(game, texts::failed(&error), false);
                return false;
            }
        }
        true
    }
}

fn tell(game: &mut Game, effect: String, good: bool) {
    game.news = vec![News {
        what: texts::EDITOR.say().into(),
        effect,
        tone: if good { Tone::Good } else { Tone::Bad },
    }];
}

/// Shows a map alone, without any battle.
fn show(game: &mut Game, map: Map) {
    let Some(mut scenario) = game.data.scenarios.values().next().cloned() else {
        return;
    };
    scenario.name = map.name.clone();
    scenario.map = KEY.into();
    scenario.objectives.clear();
    for side in &mut scenario.sides {
        side.units.clear();
        side.air.clear();
        side.works.clear();
    }
    game.data.maps.insert(KEY.into(), map);
    game.battle = Battle::new(&game.data, &scenario, 1);
    game.scenario = scenario;
    game.stage = None;
    game.news.clear();
    game.editing = Some(Editing::Map);
    game.playing = true;
    game.number += 1;
}

/// Changes the whole map under the eyes of the player.
fn put(game: &mut Game, map: Map) {
    // The view only moves when the size changes.
    if game.map().size() == map.size() {
        game.redrawn += 1;
    } else {
        game.number += 1;
    }
    game.scenario.name = map.name.clone();
    game.data.maps.insert(KEY.into(), map);
}

/// Whether the map editor is open.
pub fn editing(game: Res<Game>) -> bool {
    game.editing == Some(Editing::Map)
}

/// Whether there is a battle, and no editor.
pub fn not_editing(game: Res<Game>) -> bool {
    game.editing.is_none()
}

/// What becomes of a text after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typed {
    Going,
    Kept,
    Dropped,
}

/// Types a key at the end of a text, `most` letters long.
pub fn write(text: &mut String, key: &KeyboardInput, most: usize) -> Typed {
    match &key.logical_key {
        Key::Enter => return Typed::Kept,
        Key::Escape => return Typed::Dropped,
        Key::Backspace => {
            text.pop();
        }
        _ => {
            let typed = key.text.as_deref().unwrap_or_default();
            // What would be escaped cannot be read back from the file of a map.
            let plain = |letter: &char| !letter.escape_debug().to_string().starts_with("\\u");
            let room = most.saturating_sub(text.chars().count());
            let letters = typed.chars().filter(|letter| !letter.is_control());
            text.extend(letters.filter(plain).take(room));
        }
    }
    Typed::Going
}

/// Types the name of the map. Runs first: no other key works meanwhile.
pub fn type_name(
    mut typed: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut editor: ResMut<Editor>,
    mut game: ResMut<Game>,
) {
    if editor.naming.is_none() {
        typed.clear();
        return;
    }
    if game.editing != Some(Editing::Map) {
        editor.naming = None;
        return;
    }
    keys.reset_all();
    for key in typed.read().filter(|key| key.state == ButtonState::Pressed) {
        let Some(name) = &mut editor.naming else {
            return;
        };
        match write(name, key, NAME) {
            Typed::Kept => editor.name(&mut game),
            Typed::Dropped => editor.naming = None,
            Typed::Going => {}
        }
    }
}

/// The hexagons from one to another, both included.
pub fn line(from: Hex, to: Hex) -> impl Iterator<Item = Hex> {
    let steps = from.distance(to).max(1);
    let (start, end) = (centre(from), centre(to));
    (0..=steps).map(move |step| hex_at(start.lerp(end, step as f32 / steps as f32)))
}

/// Draws with the mouse, or chooses a part of the map.
pub fn draw(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    opened: Res<Opened>,
    (mut editor, mut game, mut pointed): (ResMut<Editor>, ResMut<Game>, ResMut<Pointed>),
) {
    let command = [
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ];
    // The letter moves with the layout of the keyboard: Z is where W is on others.
    if keys.any_pressed(command) && keys.any_just_pressed([KeyCode::KeyZ, KeyCode::KeyW]) {
        editor.undo(&mut game);
    }
    if pointed.chosen.is_some() {
        pointed.chosen = None;
    }
    if !buttons.pressed(MouseButton::Left) || opened.page.is_some() {
        if editor.stroke.is_some() {
            editor.stroke = None;
        }
        return;
    }
    let begins = buttons.just_pressed(MouseButton::Left);
    let Some(hex) = pointed.hovered else {
        return;
    };
    let from = match editor.stroke {
        _ if begins => hex,
        Some(last) if last != hex => last,
        // Still there, or a stroke that began outside the map.
        _ => return,
    };
    let reach = u32::from(editor.wide);
    let covered: HashSet<Hex> = line(from, hex)
        .flat_map(|hex| hex.neighbours().filter(move |_| reach > 0).chain([hex]))
        .filter(|hex| game.map().terrain(*hex).is_some())
        .collect();
    let editor = &mut *editor;
    editor.stroke = Some(hex);
    match editor.tab {
        Tab::Make => {}
        Tab::Again => {
            if begins {
                editor.erasing = editor.area.contains(&hex);
            }
            for hex in covered {
                if editor.erasing {
                    editor.area.remove(&hex);
                } else {
                    editor.area.insert(hex);
                }
            }
        }
        Tab::Draw => {
            if begins {
                editor.remember(game.map());
            }
            let Game { data, .. } = &mut *game;
            let Some(map) = data.maps.get_mut(KEY) else {
                return;
            };
            let mut changed = Vec::new();
            for hex in covered {
                let new = match &editor.brush {
                    Brush::Terrain(key) => map.set_terrain(hex, key, &data.terrains),
                    Brush::Height(level) => map.set_level(hex, *level),
                };
                if new {
                    changed.push(hex);
                }
            }
            if changed.is_empty() {
                return;
            }
            editor.drawn = true;
            editor.unsaved = true;
            editor.patches += changed.len();
            if editor.patches > PATCHES {
                editor.patches = 0;
                game.redrawn += 1;
                return;
            }
            for (rank, hex) in changed.iter().enumerate() {
                let picture = ground::paint_around(&data.maps[KEY], &data.terrains, Some(*hex));
                // The latest on top: only it shows everything.
                let above = 0.2 + 0.001 * (editor.patches - changed.len() + rank) as f32;
                commands.spawn((
                    Sprite {
                        custom_size: Some(picture.place.size()),
                        image: images.add(board::image(picture.width, picture.height, picture.pixels)),
                        ..default()
                    },
                    Transform::from_translation(picture.place.center().extend(above)),
                    board::Patch,
                ));
            }
        }
    }
}

/// Makes the map follow the recipe, once the mouse is released: a slider must not be built again
/// in the hand of the player. A drawing is only replaced when the player asks with the button.
pub fn follow_recipe(
    buttons: Res<ButtonInput<MouseButton>>,
    mut editor: ResMut<Editor>,
    mut game: ResMut<Game>,
    store: Res<Store>,
) {
    if !editor.changed || buttons.pressed(MouseButton::Left) {
        return;
    }
    editor.changed = false;
    if let Some(dial) = editor.moved.take() {
        dial.make_room(&mut editor.recipe);
    }
    if editor.tab == Tab::Make && !editor.drawn {
        editor.make(&mut game, &store);
    }
}

/// Writes the changes, once the mouse is released.
pub fn save(mut editor: ResMut<Editor>, mut draft: ResMut<Draft>, mut game: ResMut<Game>, store: Res<Store>) {
    if !editor.unsaved || editor.stroke.is_some() || !editor.write(&mut game, &store) {
        return;
    }
    // The map may have gone to another file: the scenario that waits goes with it.
    if let Some(key) = editor.key()
        && draft.parked().is_some_and(|scenario| scenario.map != key)
    {
        draft.follow_map(&mut game, &store, &key);
    }
}

/// Goes from the map to its scenario, or from the scenario to its map. Both are written first, and
/// both keep their tools and the changes that can be taken back.
///
/// # Errors
/// What to tell the player, who then stays there.
pub fn swap(editor: &mut Editor, draft: &mut Draft, game: &mut Game, store: &Store) -> Result<(), String> {
    game.news.clear();
    // What went wrong has already been told.
    let told = |game: &mut Game| {
        let news = game.news.pop();
        Err(news.map_or_else(String::new, |news| news.effect))
    };
    if game.editing == Some(Editing::Map) {
        editor.name(game);
        (editor.stroke, editor.changed) = (None, false);
        // Even if an earlier attempt has failed: the scenario reads the file.
        editor.unsaved = true;
        let written = editor.write(game, store);
        let Some(key) = editor.key().filter(|_| written) else {
            return told(game);
        };
        if draft.parked().is_some() {
            draft.unpark(game, store, &key)?;
            return Ok(());
        }
        let mut made = store.scenarios().into_iter();
        let made = made.find(|(_, scenario)| scenario.as_ref().is_ok_and(|scenario| scenario.map == key));
        let source = made.map_or(crate::draft::Source::On(key), |(own, _)| {
            crate::draft::Source::Own(own)
        });
        return draft.open(game, store, &source);
    }
    if !draft.park(game, store) {
        return told(game);
    }
    let map = game.scenario.map.clone();
    if editor.key().as_ref() == Some(&map) {
        let map = game.map().clone();
        show(game, map);
        return Ok(());
    }
    let own = store.map_file(&map);
    let copied = own.is_none();
    let opened = editor.open(game, store, &own.map_or(Source::Game(map), Source::File));
    if opened.is_err() {
        draft.part();
        return opened;
    }
    if copied && let Some(key) = editor.key() {
        draft.follow_map(game, store, &key);
        if game.news.is_empty() {
            let effect = texts::copied(game.map().name.say());
            tell(game, effect, true);
        }
    }
    Ok(())
}

/// Writes the map and its scenario when the player asks, each in its own file, with the text being
/// typed, and says so.
pub fn save_now(
    _: On<Activate>,
    mut editor: ResMut<Editor>,
    mut draft: ResMut<Draft>,
    mut game: ResMut<Game>,
    store: Res<Store>,
) {
    game.news.clear();
    let (map, scenario) = match game.editing {
        Some(Editing::Map) => {
            editor.name(&mut game);
            editor.unsaved = true;
            if editor.write(&mut game, &store)
                && let Some(key) = editor.key()
            {
                draft.follow_map(&mut game, &store, &key);
            }
            let scenario = draft.parked().map(|scenario| scenario.name.say().to_owned());
            (Some(game.map().name.say().to_owned()), scenario)
        }
        Some(Editing::Scenario) => {
            draft.keep(&mut game, &store);
            let mut map = None;
            // Those of the game are never written.
            if let Some(file) = store.map_file(&game.scenario.map) {
                let text = game.map().to_file(&game.data.terrains);
                if let Err(error) = store.keep_map(Some(&file), &text) {
                    tell(&mut game, texts::failed(&error), false);
                }
                map = Some(game.map().name.say().to_owned());
            }
            (map, Some(game.scenario.name.say().to_owned()))
        }
        None => return,
    };
    // Anything said meanwhile is a trouble.
    if game.news.is_empty() {
        let effect = texts::saved(map.as_deref(), scenario.as_deref());
        tell(&mut game, effect, true);
    }
}

/// Outlines the part to make again.
pub fn show_area(editor: Res<Editor>, mut gizmos: Gizmos) {
    if editor.tab == Tab::Again {
        for hex in &editor.area {
            gizmos.linestrip_2d(outline(*hex), Color::srgb_u8(0xff, 0xd8, 0x3d));
        }
    }
}

/// A button that changes the tools.
fn tool(change: impl Fn(&mut Editor) + Send + Sync + 'static) -> impl Bundle {
    observe(move |_: On<Activate>, mut editor: ResMut<Editor>| change(&mut editor))
}

pub fn wrapped() -> Node {
    Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(5),
        ..row(5.0)
    }
}

/// Fills the card of the editor.
pub fn tools(
    body: &mut ChildSpawnerCommands,
    pen: &Pen,
    game: &Game,
    (editor, samples): (&Editor, &Samples),
) {
    let (width, height) = game.map().size();
    if let Some(name) = &editor.naming {
        body.spawn(pen.bold(format!("{name}_"), 15.0, INK));
        body.spawn(pen.plain(texts::TYPING.say(), 12.0, FADED));
    }
    body.spawn(spread()).with_children(|line| {
        line.spawn(pen.plain(texts::map_size(width, height), 13.0, FADED));
        line.spawn(row(5.0)).with_children(|line| {
            line.spawn((
                pen.button(texts::RENAME.say(), editor.naming.is_some()),
                observe(|_: On<Activate>, game: Res<Game>, mut editor: ResMut<Editor>| {
                    editor.naming = match editor.naming {
                        Some(_) => None,
                        None => Some(game.map().name.say().to_owned()),
                    };
                }),
            ));
            if editor.can_undo() {
                line.spawn((
                    pen.button(texts::UNDO.say(), false),
                    observe(
                        |_: On<Activate>, mut game: ResMut<Game>, mut editor: ResMut<Editor>| {
                            editor.undo(&mut game);
                        },
                    ),
                ));
            }
        });
    });
    body.spawn((
        pen.segment(texts::ARID.say(), game.map().arid),
        observe(|_: On<Activate>, mut game: ResMut<Game>, mut editor: ResMut<Editor>| editor.dry(&mut game)),
    ));
    body.spawn((
        pen.segment(&texts::world(game.map().world), game.map().world.is_some()),
        observe(
            |_: On<Activate>, mut game: ResMut<Game>, mut editor: ResMut<Editor>| editor.travel(&mut game),
        ),
    ));
    body.spawn(grid(3)).with_children(|line| {
        for (tab, text) in [
            (Tab::Draw, texts::DRAW.say()),
            (Tab::Make, texts::MAKE.say()),
            (Tab::Again, texts::AGAIN.say()),
        ] {
            line.spawn((
                pen.segment(text, editor.tab == tab),
                tool(move |editor| editor.tab = tab),
            ));
        }
    });
    // Said here: below, it would be out of the window.
    if editor.tab != Tab::Draw {
        for news in game.news.iter().filter(|news| news.tone == Tone::Bad) {
            body.spawn(pen.bold(news.effect.clone(), 13.0, RED));
        }
    }
    match editor.tab {
        Tab::Draw => brushes(body, pen, game, (editor, samples)),
        Tab::Make => {
            body.spawn((
                pen.choice(if editor.drawn {
                    texts::MAKE_MAP.say()
                } else {
                    texts::MAKE_ANOTHER.say()
                }),
                observe(
                    |_: On<Activate>,
                     mut game: ResMut<Game>,
                     mut editor: ResMut<Editor>,
                     store: Res<Store>| {
                        editor.recipe.seed = seed();
                        editor.make(&mut game, &store);
                    },
                ),
            ));
            body.spawn(pen.plain(
                if editor.drawn {
                    texts::MAKES_ANOTHER.say()
                } else {
                    texts::MAKES_AGAIN.say()
                },
                12.0,
                FADED,
            ));
            recipe(body, pen, (editor, samples));
        }
        Tab::Again => {
            body.spawn(pen.plain(texts::CHOOSE_AREA.say(), 12.0, FADED));
            widths(body, pen, editor);
            if editor.area.is_empty() {
                body.spawn(pen.plain(texts::EMPTY_AREA.say(), 13.0, FADED));
            } else {
                body.spawn((
                    pen.choice(&texts::make_again(editor.area.len())),
                    observe(
                        |_: On<Activate>, mut game: ResMut<Game>, mut editor: ResMut<Editor>| {
                            editor.again(&mut game);
                        },
                    ),
                ));
                body.spawn((
                    pen.segment(texts::NO_AREA.say(), false),
                    tool(|editor| editor.area.clear()),
                ));
            }
            recipe(body, pen, (editor, samples));
        }
    }
}

/// The small pictures of the tools, painted like the map. Empty until an editor opens.
#[derive(Debug, Default, Resource)]
pub struct Samples {
    terrains: HashMap<String, Handle<Image>>,
    landscapes: Vec<(Kind, Handle<Image>)>,
}

/// A map to show a terrain in the middle: alone, crossed by it, or covered with it.
fn specimen(game: &Game, terrain: &Terrain) -> Option<Map> {
    let symbol = |drawing: Option<Drawing>| {
        let mut terrains = game.data.terrains.values();
        terrains
            .find(|terrain| terrain.drawing == drawing)
            .map(|terrain| terrain.symbol)
    };
    let around = match terrain.drawing {
        Some(Drawing::Road | Drawing::House | Drawing::Hut | Drawing::Gate) => symbol(None)?,
        Some(Drawing::Bridge | Drawing::Ford) => symbol(Some(Drawing::Water))?,
        _ => terrain.symbol,
    };
    let alone = matches!(
        terrain.drawing,
        Some(Drawing::House | Drawing::Hut | Drawing::Gate)
    );
    let row = |row: usize| -> String {
        let here = |column| column == 2 && (row == 2 || !alone);
        (0..5)
            .map(|column| if here(column) { terrain.symbol } else { around })
            .collect()
    };
    let rows: Vec<String> = (0..5).map(row).collect();
    // The symbols are single letters, and never quotes: the maps of the game are written so.
    let file = format!("name.fr = \"\"\ngrid = '''\n{}\n'''\n", rows.join("\n"));
    game.data.read_map(&file).ok()
}

/// Paints the pictures of the tools, the first time that an editor opens.
pub fn paint_samples(
    mut samples: ResMut<Samples>,
    mut images: ResMut<Assets<Image>>,
    (game, mut editor): (Res<Game>, ResMut<Editor>),
) {
    if !samples.landscapes.is_empty() {
        return;
    }
    let terrains = &game.data.terrains;
    let mut add = |map: &Map, place: Rect| {
        let picture = ground::sample(map, terrains, place, SAMPLE);
        images.add(board::image(picture.width, picture.height, picture.pixels))
    };
    for (key, terrain) in terrains {
        if let (Some(map), Some(middle)) = (specimen(&game, terrain), parse_position("C3")) {
            let place = Rect::from_center_size(centre(middle), SEEN);
            samples.terrains.insert(key.clone(), add(&map, place));
        }
    }
    for kind in Kind::ALL {
        let name = Words::new("");
        let recipe = Recipe::new(kind, 16, 12, 3);
        if let (Ok(map), Some(middle)) = (generator::generate(name, &recipe, terrains), parse_position("I6"))
        {
            let place = Rect::from_center_size(centre(middle), SEEN * 7.0);
            samples.landscapes.push((kind, add(&map, place)));
        }
    }
    // The tools may already be shown without them.
    editor.set_changed();
}

/// A picture that fills the width of its tile.
fn illustration(image: Handle<Image>) -> impl Bundle {
    (
        ImageNode::new(image),
        Node {
            width: percent(100),
            aspect_ratio: Some(SEEN.x / SEEN.y),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
    )
}

fn brushes(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, (editor, samples): (&Editor, &Samples)) {
    body.spawn(pen.heading(texts::TERRAIN.say()));
    body.spawn(grid(3)).with_children(|line| {
        for landscape in [None].into_iter().chain(Landscape::ALL.map(Some)) {
            let text = landscape.map_or(texts::EVERY_TERRAIN.say(), texts::country);
            line.spawn((
                pen.segment(text, editor.landscape == landscape),
                tool(move |editor| editor.landscape = landscape),
            ));
        }
    });
    let offered = |terrain: &Terrain| {
        editor
            .landscape
            .is_none_or(|landscape| terrain.belongs(landscape))
    };
    body.spawn(grid(4)).with_children(|line| {
        for (key, terrain) in game.data.terrains.iter().filter(|(_, terrain)| offered(terrain)) {
            let brush = Brush::Terrain(key.clone());
            let image = samples.terrains.get(key).cloned();
            line.spawn((
                Pen::tile(editor.brush == brush),
                tool(move |editor| editor.brush = brush.clone()),
            ))
            .with_children(|tile| {
                if let Some(image) = image {
                    tile.spawn(illustration(image));
                }
                tile.spawn(pen.caption(terrain.name.say()));
            });
        }
    });
    body.spawn(pen.heading(texts::HEIGHT.say()));
    body.spawn(grid(4)).with_children(|line| {
        for level in 0..=HIGHEST {
            let brush = Brush::Height(level);
            line.spawn((
                Pen::tile(editor.brush == brush),
                tool(move |editor| editor.brush = brush.clone()),
            ))
            .with_children(|tile| {
                // The ground, as high as the level.
                tile.spawn((
                    Node {
                        width: percent(100),
                        height: px(22),
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    },
                    children![(
                        Node {
                            width: percent(100),
                            height: px(3.0 + 6.0 * f32::from(level)),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(EARTH),
                    )],
                ));
                tile.spawn(pen.caption(&texts::metres(level)));
            });
        }
    });
    widths(body, pen, editor);
}

fn widths(body: &mut ChildSpawnerCommands, pen: &Pen, editor: &Editor) {
    body.spawn(spread()).with_children(|line| {
        line.spawn(pen.heading(texts::BRUSH.say()));
        line.spawn(Node {
            width: px(170),
            ..grid(2)
        })
        .with_children(|line| {
            for (wide, text) in [(false, texts::NARROW.say()), (true, texts::WIDE.say())] {
                line.spawn((
                    pen.segment(text, editor.wide == wide),
                    tool(move |editor| editor.wide = wide),
                ));
            }
        });
    });
}

/// The kind of landscape, then its size and what it holds.
fn recipe(body: &mut ChildSpawnerCommands, pen: &Pen, (editor, samples): (&Editor, &Samples)) {
    body.spawn(pen.heading(texts::LANDSCAPE.say()));
    body.spawn(grid(4)).with_children(|line| {
        for kind in Kind::ALL {
            let mut landscapes = samples.landscapes.iter();
            let image = landscapes.find(|(other, _)| *other == kind);
            let image = image.map(|(_, image)| image.clone());
            line.spawn((
                Pen::tile(editor.kind == kind),
                tool(move |editor| {
                    let Recipe { width, height, .. } = editor.recipe;
                    editor.kind = kind;
                    let seed = editor.recipe.seed;
                    editor.recipe = Recipe::new(kind, width, height, seed);
                    editor.changed = true;
                }),
            ))
            .with_children(|tile| {
                if let Some(image) = image {
                    tile.spawn(illustration(image));
                }
                tile.spawn(pen.caption(texts::landscape(kind)));
            });
        }
    });
    if editor.tab == Tab::Make {
        body.spawn(pen.heading(texts::SIZE.say()));
        for dial in Dial::SIZE {
            slider(body, pen, editor, dial);
        }
    }
    body.spawn(pen.heading(texts::CONTENT.say()));
    for dial in Dial::CONTENT {
        // Roads that enter the area go on: their number is not a choice there.
        if dial != Dial::Roads || editor.tab == Tab::Make {
            slider(body, pen, editor, dial);
        }
    }
    if editor.tab == Tab::Make {
        body.spawn(spread()).with_children(|line| {
            line.spawn(pen.plain(texts::RIVER.say(), 13.0, INK));
            line.spawn(Node {
                width: px(110),
                ..grid(2)
            })
            .with_children(|line| {
                for (river, text) in [(false, texts::NO.say()), (true, texts::YES.say())] {
                    line.spawn((
                        pen.segment(text, editor.recipe.river == river),
                        tool(move |editor| {
                            editor.recipe.river = river;
                            editor.changed = true;
                        }),
                    ));
                }
            });
        });
    }
}

/// The value written beside a slider.
#[derive(Debug, Component)]
struct Reading(Dial);

/// The part of a slider before its handle.
#[derive(Debug, Component)]
struct Filled;

type Handles<'w, 's> = Query<'w, 's, (&'static mut Node, Has<Filled>), Or<(With<Filled>, With<SliderThumb>)>>;

/// Moves a slider with the mouse. Only what it shows changes: building the tools again would take
/// it out of the hand of the player.
fn slide(
    dial: Dial,
    change: On<ValueChange<f32>>,
    mut commands: Commands,
    mut editor: ResMut<Editor>,
    children: Query<&Children>,
    mut handles: Handles,
    mut readings: Query<(&Reading, &mut Text)>,
) {
    let editor = editor.bypass_change_detection();
    dial.set(&mut editor.recipe, change.value);
    (editor.changed, editor.moved) = (true, Some(dial));
    let value = dial.value(&editor.recipe);
    commands.entity(change.source).insert(SliderValue(value as f32));
    for part in children.iter_descendants(change.source) {
        if let Ok((mut node, filled)) = handles.get_mut(part) {
            let place = percent(dial.place(value));
            if filled {
                node.width = place;
            } else {
                node.left = place;
            }
        }
    }
    for (_, mut text) in readings.iter_mut().filter(|(reading, _)| reading.0 == dial) {
        text.0 = texts::dialled(dial, value);
    }
}

/// A number to choose with a handle, or with a click on its line.
fn slider(body: &mut ChildSpawnerCommands, pen: &Pen, editor: &Editor, dial: Dial) {
    let value = dial.value(&editor.recipe);
    let (least, most, step) = dial.range();
    let place = percent(dial.place(value));
    let bar = |width| Node {
        position_type: PositionType::Absolute,
        left: px(0),
        width,
        top: px(6),
        height: px(4),
        border_radius: BorderRadius::all(px(2)),
        ..default()
    };
    body.spawn(row(8.0)).with_children(|line| {
        line.spawn((
            Node {
                width: px(62),
                flex_shrink: 0.0,
                ..default()
            },
            children![pen.plain(texts::dial(dial), 13.0, INK)],
        ));
        line.spawn((
            Slider {
                track_click: TrackClick::Snap,
                orientation: SliderOrientation::Horizontal,
            },
            SliderValue(value as f32),
            SliderRange::new(least as f32, most as f32),
            SliderStep(step as f32),
            Node {
                flex_grow: 1.0,
                height: px(16),
                ..default()
            },
            observe(
                move |change: On<ValueChange<f32>>,
                      commands: Commands,
                      editor: ResMut<Editor>,
                      children: Query<&Children>,
                      handles: Handles,
                      readings: Query<(&Reading, &mut Text)>| {
                    slide(dial, change, commands, editor, children, handles, readings);
                },
            ),
        ))
        .with_children(|track| {
            track.spawn((bar(percent(100)), BackgroundColor(LINE), Pickable::IGNORE));
            // As wide as the way of the handle.
            track
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(HANDLE),
                        top: px(0),
                        bottom: px(0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|way| {
                    way.spawn((bar(place), BackgroundColor(EARTH), Filled, Pickable::IGNORE));
                    way.spawn((
                        SliderThumb,
                        Node {
                            position_type: PositionType::Absolute,
                            left: place,
                            width: px(HANDLE),
                            height: px(16),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BackgroundColor(TAKEN),
                        BorderColor::all(INK),
                    ));
                });
        });
        line.spawn((
            Node {
                width: px(38),
                flex_shrink: 0.0,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            children![(pen.bold(texts::dialled(dial, value), 13.0, INK), Reading(dial))],
        ));
    });
}

/// The maps that come with the game, with their keys.
pub fn of_the_game(game: &Game) -> impl Iterator<Item = (&String, &Map)> {
    let maps = game.data.maps.iter();
    maps.filter(|(key, _)| *key != KEY && !key.starts_with(OWN))
}

/// The page of the menu: a new map, those of the player, and those of the game to copy.
pub fn maps(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    let ask = |request: Request| {
        observe(move |_: On<Activate>, mut menu: ResMut<Menu>| menu.asked = Some(request.clone()))
    };
    said(body, pen, menu);
    body.spawn((pen.choice(texts::NEW_MAP.say()), ask(Request::Edit(Source::New))));
    body.spawn(pen.bold(texts::MY_MAPS.say(), 15.0, INK));
    if menu.maps.is_empty() {
        body.spawn(pen.plain(texts::NO_OWN_MAP.say(), 14.0, FADED));
    }
    for (path, name) in &menu.maps {
        body.spawn(sheet()).with_children(|card| {
            card.spawn(spread()).with_children(|line| {
                line.spawn(column(1.0)).with_children(|text| {
                    text.spawn(pen.plain(name.clone().unwrap_or_else(|why| why), 14.0, INK));
                });
                line.spawn(row(8.0)).with_children(|end| {
                    if name.is_ok() {
                        end.spawn((
                            pen.button(texts::OPEN.say(), false),
                            ask(Request::Edit(Source::File(path.clone()))),
                        ));
                    }
                    let sure = menu.is_sure(path);
                    let text = if sure {
                        texts::SURE.say()
                    } else {
                        texts::DELETE.say()
                    };
                    end.spawn((pen.button(text, sure), ask(Request::DeleteMap(path.clone()))));
                });
            });
        });
    }
    body.spawn(pen.bold(texts::GAME_MAPS.say(), 15.0, INK));
    body.spawn(wrapped()).with_children(|line| {
        for (key, map) in of_the_game(game) {
            line.spawn((
                pen.button(map.name.say(), false),
                ask(Request::Edit(Source::Game(key.clone()))),
            ));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::{Selection, Tracer};
    use crate::store::tests::empty;
    use crate::{menu, view};
    use lisiere_rules::data::GameData;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    fn app(name: &str) -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .insert_resource(empty(name))
            .init_resource::<Opened>()
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .init_resource::<crate::draft::Draft>()
            .init_resource::<Selection>()
            .init_resource::<view::Pointed>()
            .init_resource::<Tracer>()
            .init_resource::<Assets<Image>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<AppExit>()
            .add_message::<KeyboardInput>()
            .add_systems(
                Update,
                (
                    type_name,
                    menu::serve,
                    (draw, follow_recipe, save).chain().run_if(editing),
                    menu::keep,
                )
                    .chain(),
            );
        app
    }

    fn asks(app: &mut App, request: Request) {
        app.world_mut().resource_mut::<Menu>().asked = Some(request);
        app.update();
    }

    /// Presses the button on the first hexagon, goes through the others, then lets go.
    fn stroke(app: &mut App, positions: &[&str]) {
        for (rank, position) in positions.iter().enumerate() {
            app.world_mut().resource_mut::<Pointed>().hovered = Some(at(position));
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.clear();
            if rank == 0 {
                buttons.press(MouseButton::Left);
            }
            app.update();
        }
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.release_all();
        app.update();
    }

    fn change(app: &mut App, change: impl Fn(&mut Editor, &mut Game, &Store)) {
        app.world_mut().resource_scope(|world, mut editor: Mut<Editor>| {
            world.resource_scope(|world, mut game: Mut<Game>| {
                change(&mut editor, &mut game, world.resource::<Store>());
            });
        });
        app.update();
    }

    fn map(app: &App) -> &Map {
        app.world().resource::<Game>().map()
    }

    /// The maps written in the folder of the player.
    fn files(app: &App) -> Vec<(PathBuf, Map)> {
        let (game, store) = (app.world().resource::<Game>(), app.world().resource::<Store>());
        let list = store.maps(&game.data).into_iter();
        list.map(|(path, _)| {
            let map = store.read_map(&game.data, &path).expect("sound");
            (path, map)
        })
        .collect()
    }

    /// Without what is only worked out for battles.
    fn same(one: &Map, other: &Map) -> bool {
        let content = |map: &Map| -> Vec<_> {
            map.hexes()
                .map(|(hex, key)| (key.to_owned(), map.level(hex)))
                .collect()
        };
        one.name == other.name && one.size() == other.size() && content(one) == content(other)
    }

    #[test]
    fn a_dry_country_is_kept() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = lisiere_rules::data::GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data, scenario, battle);
        let map = game.map().clone();
        show(&mut game, map);
        let mut editor = Editor::default();
        editor.dry(&mut game);
        assert!(game.map().arid && editor.unsaved);
        let file = game.map().to_file(&game.data.terrains);
        assert!(game.data.read_map(&file).expect("read again").arid);
        editor.undo(&mut game);
        assert!(!game.map().arid);
    }

    #[test]
    fn a_map_is_drawn_written_and_taken_back() {
        let mut app = app("draw");
        asks(&mut app, Request::Edit(Source::Game("farm".into())));
        let before = map(&app).clone();
        change(&mut app, |editor, _, _| {
            editor.brush = Brush::Terrain("water".into())
        });
        // The mouse jumps over two hexagons.
        stroke(&mut app, &["E2", "E5"]);
        for position in ["E2", "E3", "E4", "E5"] {
            assert_eq!(map(&app).terrain(at(position)), Some("water"), "{position}");
        }
        change(&mut app, |editor, _, _| {
            editor.brush = Brush::Height(2);
            editor.wide = true;
        });
        stroke(&mut app, &["H8"]);
        let raised = map(&app).hexes().filter(|(hex, _)| map(&app).level(*hex) == 2);
        assert_eq!(raised.count(), 7);
        let written = files(&app);
        assert_eq!(written.len(), 1, "a single file");
        assert!(same(&written[0].1, map(&app)));
        change(&mut app, |editor, game, _| editor.undo(game));
        change(&mut app, |editor, game, _| editor.undo(game));
        assert!(same(map(&app), &before) && same(&files(&app)[0].1, &before));
        assert!(!app.world().resource::<Editor>().can_undo());
        let game = app.world().resource::<Game>();
        assert!(!game.data.maps["farm"].is_hilly(), "the game keeps its own");
    }

    #[test]
    fn a_new_whole_map_never_replaces_a_drawing() {
        let mut app = app("make");
        asks(&mut app, Request::Edit(Source::New));
        change(&mut app, |editor, game, store| {
            editor.recipe.width = 14;
            editor.make(game, store);
        });
        assert_eq!((map(&app).size().0, files(&app).len()), (14, 1), "same file");
        change(&mut app, |editor, _, _| {
            editor.tab = Tab::Draw;
            editor.brush = Brush::Height(3);
        });
        stroke(&mut app, &["C3"]);
        let drawing = map(&app).clone();
        change(&mut app, |editor, game, store| editor.make(game, store));
        let written = files(&app);
        assert_eq!(written.len(), 2);
        assert!(written.iter().any(|(_, map)| same(map, &drawing)));
        assert_ne!(map(&app).name, drawing.name);
    }

    #[test]
    fn only_the_chosen_part_is_made_again() {
        let mut app = app("again");
        asks(&mut app, Request::Edit(Source::Game("village".into())));
        let before = map(&app).clone();
        change(&mut app, |editor, _, _| {
            editor.tab = Tab::Again;
            editor.wide = true;
            editor.recipe = Recipe::new(Kind::Forest, 10, 10, 1);
        });
        stroke(&mut app, &["H8", "M8"]);
        change(&mut app, |editor, _, _| editor.wide = false);
        stroke(&mut app, &["H8"]);
        let area = app.world().resource::<Editor>().area.clone();
        assert!(
            area.contains(&at("J8")) && !area.contains(&at("H8")),
            "a click takes out"
        );
        change(&mut app, |editor, game, _| editor.again(game));
        let now = map(&app);
        assert!(!same(now, &before));
        for (hex, key) in before.hexes().filter(|(hex, _)| !area.contains(hex)) {
            assert_eq!((now.terrain(hex), now.level(hex)), (Some(key), before.level(hex)));
        }
    }

    #[test]
    fn a_name_is_typed_without_moving_anything_else() {
        let mut app = app("name");
        asks(&mut app, Request::Edit(Source::New));
        change(&mut app, |editor, _, _| editor.naming = Some("A".into()));
        let mut press = |key: Key, text: Option<&str>| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyT);
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::KeyT,
                logical_key: key,
                state: ButtonState::Pressed,
                text: text.map(Into::into),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
            let keys = app.world().resource::<ButtonInput<KeyCode>>();
            assert!(!keys.just_pressed(KeyCode::KeyT));
        };
        for text in ["é", "\"", "x", "\u{301}"] {
            press(Key::Character(text.into()), Some(text));
        }
        press(Key::Enter, Some("\r"));
        app.update();
        assert_eq!(map(&app).name.french(), "Aé\"x");
        assert_eq!(files(&app)[0].1.name.french(), "Aé\"x");
    }

    #[test]
    fn maps_are_opened_again_and_deleted_after_two_requests() {
        let mut app = app("files");
        asks(&mut app, Request::Edit(Source::Game("line".into())));
        let drawing = map(&app).clone();
        let path = files(&app)[0].0.clone();
        asks(&mut app, Request::DeleteMap(path.clone()));
        asks(&mut app, Request::DeleteMap(path.clone()));
        assert!(path.exists(), "the map under the pencil stays");
        asks(&mut app, Request::Start("farm".into(), 0, None));
        assert!(app.world().resource::<Game>().editing.is_none());
        asks(&mut app, Request::Edit(Source::File(path.clone())));
        assert!(same(map(&app), &drawing));
        asks(&mut app, Request::Start("farm".into(), 0, None));
        asks(&mut app, Request::DeleteMap(path.clone()));
        assert!(path.exists());
        asks(&mut app, Request::DeleteMap(path.clone()));
        assert!(!path.exists());
    }

    #[test]
    fn dials_stay_on_round_numbers() {
        let mut recipe = Recipe::new(Kind::Plain, 20, 20, 1);
        for (dial, asked, expected) in [
            (Dial::Width, 60.9, 60),
            (Dial::Width, 24.8, 24),
            (Dial::Height, 0.0, 10),
            (Dial::Woods, 13.0, 15),
            (Dial::Sea, 500.0, 90),
            (Dial::Rocks, -3.0, 0),
            (Dial::Roads, 2.4, 2),
        ] {
            dial.set(&mut recipe, asked);
            assert_eq!(dial.value(&recipe), expected, "{dial:?}");
        }
        assert_eq!((Dial::Width.place(10), Dial::Width.place(200)), (0.0, 100.0));
    }

    #[test]
    fn a_slider_moves_without_being_built_again() {
        let mut app = app("slider");
        let pen_fonts = crate::Fonts {
            title: Handle::default(),
            bold: Handle::default(),
            medium: Handle::default(),
        };
        app.world_mut().commands().spawn_empty().with_children(|body| {
            slider(body, &Pen(&pen_fonts), &Editor::default(), Dial::Woods);
        });
        app.update();
        app.world_mut().clear_trackers();
        let mut sliders = app.world_mut().query_filtered::<Entity, With<Slider>>();
        let source = sliders.single(app.world()).expect("one slider");
        app.world_mut().trigger(ValueChange {
            source,
            value: 43.0_f32,
            is_final: false,
        });
        app.update();
        assert_eq!(app.world().resource::<Editor>().recipe.woods, 45);
        assert_eq!(app.world().get::<SliderValue>(source), Some(&SliderValue(45.0)));
        let mut texts = app.world_mut().query_filtered::<&Text, With<Reading>>();
        assert_eq!(texts.single(app.world()).expect("a value").0, "45 %");
        let mut handles = app.world_mut().query_filtered::<&Node, With<SliderThumb>>();
        assert_eq!(handles.single(app.world()).expect("a handle").left, percent(50));
        assert!(!app.world().resource_ref::<Editor>().is_changed());
    }

    #[test]
    fn the_button_saves_the_map_with_the_name_being_typed() {
        let mut app = app("button");
        let button = app.world_mut().spawn(observe(save_now)).id();
        asks(&mut app, Request::Edit(Source::New));
        change(&mut app, |editor, _, _| editor.naming = Some("Le gué".into()));
        app.world_mut().trigger(Activate { entity: button });
        app.update();
        assert_eq!(files(&app)[0].1.name.french(), "Le gué");
        let news = &app.world().resource::<Game>().news;
        assert!(news[0].tone == Tone::Good && news[0].effect.contains("Le gué"));
        // Without a folder, it must not claim to have saved.
        app.insert_resource(Store(None));
        app.world_mut().trigger(Activate { entity: button });
        app.update();
        assert!(app.world().resource::<Game>().news[0].tone == Tone::Bad);
    }

    #[test]
    fn nothing_is_lost_between_the_map_and_its_scenario() {
        let mut app = app("swap");
        let button = app.world_mut().spawn(observe(save_now)).id();
        let past = |app: &App| app.world().resource::<Editor>().past.len();
        let scenario = |app: &App| app.world().resource::<Game>().scenario.clone();
        asks(&mut app, Request::Edit(Source::New));
        change(&mut app, |editor, _, _| {
            (editor.tab, editor.brush) = (Tab::Draw, Brush::Height(3))
        });
        stroke(&mut app, &["C3"]);
        assert_eq!(past(&app), 1);
        asks(&mut app, Request::Swap);
        let game = app.world().resource::<Game>();
        assert_eq!(game.editing, Some(Editing::Scenario));
        assert!(game.scenario.map.starts_with(OWN));
        app.world_mut().resource_scope(|_, mut game: Mut<Game>| {
            game.scenario.toggle_objective("Le bois", "C3");
            game.scenario.turns = 7;
        });
        asks(&mut app, Request::Swap);
        assert_eq!(app.world().resource::<Game>().editing, Some(Editing::Map));
        assert_eq!(past(&app), 1, "the changes can still be taken back");
        assert_eq!(files(&app).len(), 1, "the same map");
        // The objective is now under water.
        change(&mut app, |editor, _, _| {
            editor.brush = Brush::Terrain("water".into())
        });
        stroke(&mut app, &["C3"]);
        app.world_mut().trigger(Activate { entity: button });
        app.update();
        assert!(app.world().resource::<Game>().news[0].tone == Tone::Good);
        let store = app.world().resource::<Store>();
        assert_eq!(store.scenarios().len(), 1);
        assert_eq!(
            store.scenarios()[0].1.as_ref().map(|written| written.turns),
            Ok(7)
        );
        asks(&mut app, Request::Swap);
        let back = scenario(&app);
        assert_eq!((back.turns, back.objectives.len()), (7, 1));
        assert_ne!(back.objectives[0].at, "C3", "on the shore");
        assert!(
            app.world().resource::<Game>().news[0].tone == Tone::Bad,
            "it says so"
        );
        assert_eq!(map(&app).terrain(at("C3")), Some("water"));
    }

    #[test]
    fn the_map_of_the_game_is_copied_for_its_scenario() {
        let mut app = app("swap-copy");
        asks(
            &mut app,
            Request::Draft(crate::draft::Source::Game("farm".into())),
        );
        let before = app.world().resource::<Game>().scenario.clone();
        assert!(!before.map.starts_with(OWN));
        asks(&mut app, Request::Swap);
        assert_eq!(files(&app).len(), 1);
        asks(&mut app, Request::Swap);
        let mut after = app.world().resource::<Game>().scenario.clone();
        assert!(after.map.starts_with(OWN));
        after.map.clone_from(&before.map);
        assert_eq!(after, before);
        // Without a folder, the player stays where the work is.
        app.insert_resource(Store(None));
        app.world_mut().resource_mut::<Game>().scenario.turns = 3;
        asks(&mut app, Request::Swap);
        assert_eq!(app.world().resource::<Game>().scenario.turns, 3);
    }

    #[test]
    fn the_map_follows_the_recipe_but_never_replaces_a_drawing() {
        let mut app = app("follow");
        asks(&mut app, Request::Edit(Source::New));
        let sand = |app: &App| map(app).hexes().filter(|(_, key)| *key == "sand").count();
        assert_eq!(sand(&app), 0);
        change(&mut app, |editor, _, _| {
            editor.recipe = Recipe::new(Kind::Desert, 20, 20, 5);
            editor.changed = true;
        });
        assert!(sand(&app) > 200);
        // More woods than there is room for: the sand gives way.
        change(&mut app, |editor, _, _| {
            Dial::Woods.set(&mut editor.recipe, 60.0);
            (editor.changed, editor.moved) = (true, Some(Dial::Woods));
        });
        let woods = map(&app).hexes().filter(|(_, key)| *key == "wood").count();
        assert_eq!(woods, 240, "60 % of 400");
        assert!(app.world().resource::<Game>().news.is_empty());
        change(&mut app, |editor, _, _| editor.drawn = true);
        let before = map(&app).clone();
        change(&mut app, |editor, _, _| {
            editor.recipe = Recipe::new(Kind::Town, 20, 20, 5);
            editor.changed = true;
        });
        assert!(same(map(&app), &before));
        assert_eq!(files(&app).len(), 1);
    }

    #[test]
    fn every_tool_has_its_picture() {
        let mut app = app("samples");
        app.init_resource::<Samples>().add_systems(Update, paint_samples);
        app.update();
        let samples = app.world().resource::<Samples>();
        let game = app.world().resource::<Game>();
        assert_eq!(samples.terrains.len(), game.data.terrains.len());
        assert_eq!(samples.landscapes.len(), Kind::ALL.len());
    }
}
