//! What the bar, the panels and the windows share: colours, texts, buttons, and what is open.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{Pressed, UiGlobalTransform};
use bevy::ui_widgets::Button;

use crate::menu::{Menu, Request};
use crate::{Fonts, Game, board};

pub const PAPER: Color = Color::srgb_u8(0xdf, 0xd4, 0xb6);
pub const SHEET: Color = Color::srgb_u8(0xf8, 0xf2, 0xe1);
pub const INK: Color = Color::srgb_u8(0x33, 0x2e, 0x26);
pub const FADED: Color = Color::srgb_u8(0x75, 0x6b, 0x55);
/// What rises, or fills.
pub const EARTH: Color = Color::srgb_u8(0x9a, 0x74, 0x43);
pub const LINE: Color = Color::srgb_u8(0xc9, 0xbc, 0x9a);
/// Only for the player's losses, and for what is forbidden.
pub const RED: Color = Color::srgb_u8(0xa8, 0x32, 0x2a);
/// What can be done now.
pub const ORANGE: Color = Color::srgb_u8(0xc9, 0x7a, 0x1e);
pub const GREEN: Color = Color::srgb_u8(0x2a, 0x6b, 0x34);
pub const TAKEN: Color = Color::srgb_u8(0xff, 0xd8, 0x3d);

/// A part of the window that is filled again when the battle changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum Slot {
    /// The bar above the map: who plays, and which phase it is.
    Bar,
    /// What to do now.
    Todo,
    /// The units about to receive an order.
    Chosen,
    /// The hexagon pointed at.
    Place,
    /// What has just happened.
    News,
    /// The list of the player's units.
    Troops,
    /// The tools of the map editor.
    Tools,
    /// The window over the map.
    Page,
}

/// What fills the window over the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The menu.
    Home,
    Scenarios,
    /// The wars that have campaigns.
    Campaigns,
    /// The campaigns of the war chosen, with their battles.
    Battles,
    /// The saved games.
    Saves,
    /// The maps to edit.
    Maps,
    /// The scenarios to edit.
    Drafts,
    Settings,
    Help,
    /// What the battle is about, and its objectives.
    Mission,
    /// Between two battles of a campaign: what has happened, and what comes next.
    Between,
    /// How to use the troops.
    Tips,
    /// The rules, all of them or those of a unit.
    Rules,
}

impl Page {
    /// For the command line.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "scenarios" => Some(Self::Scenarios),
            "campagnes" => Some(Self::Campaigns),
            "batailles" => Some(Self::Battles),
            "parties" => Some(Self::Saves),
            "cartes" => Some(Self::Maps),
            "composer" => Some(Self::Drafts),
            "mission" => Some(Self::Mission),
            "bilan" => Some(Self::Between),
            "astuces" => Some(Self::Tips),
            "regles" => Some(Self::Rules),
            _ => None,
        }
    }
}

/// The order of the list of troops.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sort {
    /// Those that can still do something first.
    #[default]
    Busy,
    /// Always the same, as in the scenario.
    Fixed,
}

/// What the player has opened.
#[derive(Debug, Default, Resource)]
pub struct Opened {
    pub troops: bool,
    /// How the list of troops is sorted.
    pub sort: Sort,
    pub page: Option<Page>,
    /// The kind of unit whose rules are shown, or all of them.
    pub rules: Option<String>,
}

impl Opened {
    /// Opens a page, or closes it.
    pub fn turn(&mut self, page: Page) {
        self.page = (self.page != Some(page)).then_some(page);
    }

    /// Opens the rules, all of them or those of a kind of unit.
    pub fn read(&mut self, kind: Option<String>) {
        self.rules = kind;
        self.page = Some(Page::Rules);
    }

    /// Leaves a page: for the menu it comes from, or for the battle under way.
    pub fn leave(&mut self, playing: bool) {
        let inner = matches!(
            self.page,
            Some(Page::Scenarios | Page::Campaigns | Page::Saves | Page::Maps | Page::Drafts)
        );
        self.page = if self.page == Some(Page::Battles) {
            Some(Page::Campaigns)
        } else {
            (inner || !playing).then_some(Page::Home)
        };
    }
}

/// Opens and closes with the keyboard.
pub fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    mut opened: ResMut<Opened>,
    mut menu: ResMut<Menu>,
) {
    if keys.just_pressed(KeyCode::KeyT) && game.editing.is_none() {
        opened.troops = !opened.troops;
    }
    if keys.just_pressed(KeyCode::F1) {
        opened.turn(Page::Help);
    }
    if keys.just_pressed(KeyCode::F2) {
        opened.turn(Page::Settings);
    }
    if keys.just_pressed(KeyCode::KeyO) && game.playing && game.editing.is_none() {
        opened.turn(Page::Mission);
    }
    if keys.just_pressed(KeyCode::KeyI) && game.playing && game.editing.is_none() {
        opened.turn(Page::Tips);
    }
    if keys.just_pressed(KeyCode::F10) {
        opened.turn(Page::Home);
    }
    if keys.just_pressed(KeyCode::F5) && game.playing && game.editing.is_none() && !game.battle.is_over() {
        menu.asked = Some(Request::Save);
    }
    if opened.page.is_some() && keys.just_pressed(KeyCode::Escape) {
        opened.leave(game.playing);
    }
    // The menu cannot be closed on nothing.
    if opened.page.is_none() && !game.playing {
        opened.page = Some(Page::Home);
    }
}

/// How long a click stays visible, in seconds, and how dark it begins.
const FLASH: f32 = 0.35;
const DARK: f32 = 0.55;

/// Outlines the button under the mouse.
pub fn hover(
    mut commands: Commands,
    new: Query<Entity, (With<Button>, Without<Hovered>)>,
    changed: Query<(Entity, &Hovered), Changed<Hovered>>,
) {
    for button in &new {
        commands.entity(button).insert(Hovered::default());
    }
    for (button, hovered) in &changed {
        if hovered.get() {
            commands.entity(button).insert(Outline::new(px(2), px(0), ORANGE));
        } else {
            commands.entity(button).remove::<Outline>();
        }
    }
}

/// The mark of a click, that fades. It lies over the button, which is often built again at once.
#[derive(Debug, Component)]
pub struct Flash(f32);

/// Marks a button as soon as it is pressed.
pub fn flash(
    pressed: On<Insert<Pressed>>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform), With<Button>>,
    mut commands: Commands,
) {
    let Ok((node, place)) = buttons.get(pressed.entity) else {
        return;
    };
    let scale = node.inverse_scale_factor();
    let size = node.size() * scale;
    let corner = place.translation * scale - size / 2.0;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(corner.x),
            top: px(corner.y),
            width: px(size.x),
            height: px(size.y),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(ORANGE.with_alpha(DARK)),
        GlobalZIndex(20),
        Pickable::IGNORE,
        Flash(FLASH),
    ));
}

/// Fades the marks of the clicks away.
pub fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut marks: Query<(Entity, &mut Flash, &mut BackgroundColor)>,
) {
    for (mark, mut flash, mut color) in &mut marks {
        flash.0 -= time.delta_secs();
        if flash.0 <= 0.0 {
            commands.entity(mark).despawn();
        } else {
            color.0.set_alpha(DARK * flash.0 / FLASH);
        }
    }
}

type Written = (Text, TextFont, TextColor);

/// Writes with the fonts of the game.
pub struct Pen<'a>(pub &'a Fonts);

impl Pen<'_> {
    fn write(text: impl Into<String>, font: &Handle<Font>, size: f32, color: Color) -> Written {
        let font = TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        };
        (Text::new(text), font, TextColor(color))
    }

    pub fn title(&self, text: impl Into<String>, size: f32) -> Written {
        Self::write(text, &self.0.title, size, INK)
    }

    pub fn bold(&self, text: impl Into<String>, size: f32, color: Color) -> Written {
        Self::write(text, &self.0.bold, size, color)
    }

    pub fn plain(&self, text: impl Into<String>, size: f32, color: Color) -> Written {
        Self::write(text, &self.0.medium, size, color)
    }

    /// A button, yellow when it is on. What it does is added with `observe`.
    pub fn button(&self, text: &str, on: bool) -> impl Bundle + use<> {
        (
            Button,
            Node {
                padding: UiRect::axes(px(9), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(if on { TAKEN } else { SHEET }),
            BorderColor::all(FADED),
            children![self.bold(text, 13.0, INK)],
        )
    }

    /// A wide button of the menu.
    pub fn choice(&self, text: &str) -> impl Bundle + use<> {
        (
            Button,
            Node {
                padding: UiRect::axes(px(14), px(8)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(FADED),
            children![self.bold(text, 16.0, INK)],
        )
    }

    /// A button as wide as its neighbours of a [`grid`], yellow when it is on.
    pub fn segment(&self, text: &str, on: bool) -> impl Bundle + use<> {
        (
            Button,
            Node {
                padding: UiRect::axes(px(4), px(5)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(if on { TAKEN } else { SHEET }),
            BorderColor::all(if on { INK } else { LINE }),
            children![self.bold(text, 13.0, INK)],
        )
    }

    /// The same with a picture above its name. The picture is added with `with_children`, first.
    pub fn tile(on: bool) -> impl Bundle {
        (
            Button,
            Node {
                padding: UiRect::all(px(2)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(5)),
                align_items: AlignItems::Center,
                ..column(2.0)
            },
            BackgroundColor(if on { TAKEN } else { SHEET }),
            BorderColor::all(if on { INK } else { LINE }),
        )
    }

    /// The name under the picture of a tile.
    pub fn caption(&self, text: &str) -> impl Bundle + use<> {
        // A long word would come out of the tile.
        let longest = text.split_whitespace().map(|word| word.chars().count()).max();
        let size = if longest > Some(12) { 9.0 } else { 10.5 };
        (self.plain(text, size, INK), TextLayout::justify(Justify::Center))
    }

    /// Begins a part of a card.
    pub fn heading(&self, text: &str) -> impl Bundle + use<> {
        (
            Node {
                margin: UiRect::top(px(5)),
                ..default()
            },
            children![self.bold(text, 11.0, FADED)],
        )
    }

    /// A small word in a frame, filled when it is about now.
    pub fn chip(&self, text: &str, color: Color, filled: bool) -> impl Bundle + use<> {
        let ink = if filled { SHEET } else { color };
        (
            Node {
                padding: UiRect::axes(px(6), px(1)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(if filled { color } else { Color::NONE }),
            BorderColor::all(color),
            children![self.bold(text, 11.0, ink)],
        )
    }
}

/// A line with its first item on the left and its last one on the right.
pub fn spread() -> Node {
    Node {
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        column_gap: px(6),
        ..default()
    }
}

/// Items side by side.
pub fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

/// Items in columns of the same width.
pub fn grid(columns: u16) -> Node {
    Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::flex(columns, 1.0),
        column_gap: px(5),
        row_gap: px(5),
        ..default()
    }
}

pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

/// A sheet of paper with a border.
pub fn sheet() -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(11), px(9)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            flex_shrink: 0.0,
            ..column(5.0)
        },
        BackgroundColor(SHEET),
        BorderColor::all(LINE),
    )
}

/// Fills a slot again.
pub fn refill(
    commands: &mut Commands,
    slots: &Query<(Entity, &Slot)>,
    slot: Slot,
    write: impl FnOnce(&mut ChildSpawnerCommands),
) {
    if let Some((entity, _)) = slots.iter().find(|(_, other)| **other == slot) {
        commands.entity(entity).despawn_children().with_children(write);
    }
}

/// The colour of a side, dark enough for texts.
pub fn side_color(game: &Game, side: usize) -> Color {
    let nation = &game.scenario.sides[side].nation;
    board::color(game.data.nations[nation].color).darker(0.35)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_click_stays_visible_after_its_button_is_gone() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_observer(flash)
            .add_systems(Update, (hover, fade));
        let button = app.world_mut().spawn((Button, Node::default())).id();
        app.update();
        app.update();
        assert!(app.world().get::<Hovered>(button).is_some());
        app.world_mut().entity_mut(button).insert(Pressed);
        app.world_mut().flush();
        app.world_mut().despawn(button);
        let marks = |app: &mut App| app.world_mut().query::<&Flash>().iter(app.world()).count();
        app.update();
        assert_eq!(marks(&mut app), 1);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        assert_eq!(marks(&mut app), 0);
    }
}
