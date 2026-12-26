//! The Settings window: a sidebar with one view per topic (`Tab`), in the RAGNA look
//! (`theme`) and the chosen language (`i18n`).

use egui::{
    Align, AtomExt as _, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Vec2,
};
use ragna_voice_platform::permissions::{Permission, Status};

use ragna_voice_core::language::{self as lang, Language};

use crate::i18n::{Choice, Locale, Text};
use crate::models;
use crate::theme::{self, FG, FG_MUTED, FG_SUBTLE, LINE, SURFACE};

/// The size the Settings window opens with.
pub const SIZE: Vec2 = Vec2::new(660.0, 580.0);

const SIDEBAR_WIDTH: f32 = 180.0;

const COPYRIGHT: &str = "© 2026 Sven Stadhouders";

/// The views Settings is split into, in sidebar order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    General,
    Interface,
    Model,
    Permissions,
    Privacy,
    About,
}

impl Tab {
    const ALL: [Self; 6] = [
        Self::General,
        Self::Interface,
        Self::Model,
        Self::Permissions,
        Self::Privacy,
        Self::About,
    ];

    fn label(self, t: &Text) -> &'static str {
        match self {
            Self::General => t.tab_general,
            Self::Interface => t.tab_interface,
            Self::Model => t.tab_model,
            Self::Permissions => t.tab_permissions,
            Self::Privacy => t.tab_privacy,
            Self::About => t.tab_about,
        }
    }

    fn icon(self) -> egui::ImageSource<'static> {
        match self {
            Self::General => egui::include_image!("../assets/icons/settings.svg"),
            Self::Interface => egui::include_image!("../assets/icons/app-window.svg"),
            Self::Model => egui::include_image!("../assets/icons/cpu.svg"),
            Self::Permissions => egui::include_image!("../assets/icons/key-round.svg"),
            Self::Privacy => egui::include_image!("../assets/icons/shield-check.svg"),
            Self::About => egui::include_image!("../assets/icons/info.svg"),
        }
    }
}

/// What Settings shows. Built by the app every frame.
#[derive(Debug)]
pub struct View<'a> {
    /// The open tab; the sidebar edits it in place.
    pub tab: &'a mut Tab,
    /// The interface language in effect.
    pub locale: Locale,
    /// The interface language setting; the picker edits it in place.
    pub app_language: &'a mut Choice,
    pub microphone: Status,
    pub accessibility: Status,
    /// The overlay preference; the toggle edits it in place.
    pub show_timer: &'a mut bool,
    /// The transcription language; the picker edits it in place.
    pub language: &'a mut Language,
    /// Whether the Model in use can transcribe other languages than English.
    pub multilingual: bool,
    /// The names of [`lang::LANGUAGES`] in the interface language, in the same order.
    pub language_names: &'a [String],
    pub models: &'a [models::Row],
    /// A download is running, so the other Download buttons are disabled.
    pub downloading: bool,
    /// The last Model download, delete or load failure.
    pub model_error: Option<&'a str>,
}

/// A button the user clicked. The app performs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Permission(PermissionAction),
    Model(models::Action),
    /// Open the licence texts of the software the app is built from.
    OpenLicences,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionAction {
    /// Show the system prompt (after clearing a denied or stale entry).
    Grant(Permission),
    OpenSettings(Permission),
}

/// Draws Settings into `ui`, filling it.
pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) -> Option<Action> {
    theme::apply(ui.style_mut());
    let t = view.locale.text();
    let mut action = None;
    egui::Panel::left("settings-nav")
        .resizable(false)
        .exact_size(SIDEBAR_WIDTH)
        .frame(
            egui::Frame::new()
                .fill(SURFACE)
                .inner_margin(Margin::symmetric(10, 20)),
        )
        .show(ui, |ui| nav(ui, t, view));
    egui::Frame::new()
        .fill(theme::CANVAS)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            // Salted by tab, so each keeps its own scroll position.
            egui::ScrollArea::vertical()
                .id_salt(*view.tab)
                .show(ui, |ui| match *view.tab {
                    Tab::General => general(ui, t, view),
                    Tab::Interface => interface(ui, t, view),
                    Tab::Model => card(ui, |ui| {
                        action = models::show(
                            ui,
                            view.locale,
                            view.models,
                            view.downloading,
                            view.model_error,
                        )
                        .map(Action::Model);
                    }),
                    Tab::Permissions => card(ui, |ui| {
                        permission(ui, t, Permission::Microphone, view.microphone, &mut action);
                        divider(ui);
                        permission(
                            ui,
                            t,
                            Permission::Accessibility,
                            view.accessibility,
                            &mut action,
                        );
                    }),
                    Tab::Privacy => card(ui, |ui| privacy(ui, t)),
                    Tab::About => {
                        header(ui);
                        ui.add_space(16.0);
                        card(ui, |ui| {
                            statements(
                                ui,
                                &[
                                    (t.version, env!("CARGO_PKG_VERSION")),
                                    (t.engine, "whisper.cpp"),
                                    (t.licence, t.licence_names),
                                ],
                            );
                        });
                        if external_link(ui, t.open_source_licences) {
                            action = Some(Action::OpenLicences);
                        }
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(COPYRIGHT)
                                .font(theme::regular(11.0))
                                .color(FG_SUBTLE),
                        );
                    }
                });
        });
    action
}

/// The sidebar. A dot marks Permissions while one is missing.
fn nav(ui: &mut egui::Ui, t: &Text, view: &mut View<'_>) {
    let missing = view.microphone != Status::Granted || view.accessibility != Status::Granted;
    ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.spacing_mut().interact_size.y = 28.0;
        for tab in Tab::ALL {
            let selected = *view.tab == tab;
            let color = if selected { FG } else { FG_MUTED };
            let label = RichText::new(tab.label(t))
                .font(theme::medium(13.0))
                .color(color);
            let icon = egui::Image::new(tab.icon())
                .tint(color)
                .atom_size(Vec2::splat(16.0));
            let mut button = egui::Button::selectable(selected, (icon, label)).gap(8.0);
            if selected {
                button = button.fill(theme::NAVY_700);
            }
            let response = ui.add(button);
            if response.clicked() {
                *view.tab = tab;
            }
            if tab == Tab::Permissions && missing {
                let dot = response.rect.right_center() - egui::vec2(12.0, 0.0);
                ui.painter().circle_filled(dot, 3.0, theme::ERROR);
                response.on_hover_text(t.not_granted);
            }
        }
    });
}

fn general(ui: &mut egui::Ui, t: &Text, view: &mut View<'_>) {
    card(ui, |ui| {
        language_row(ui, t, view.language, view.multilingual, view.language_names);
    });
    usage(ui, t);
}

fn interface(ui: &mut egui::Ui, t: &Text, view: &mut View<'_>) {
    card(ui, |ui| {
        app_language_row(ui, t, view.locale, view.app_language);
        divider(ui);
        row(ui, t.show_timer, t.show_timer_description, |ui| {
            toggle(ui, &mut *view.show_timer);
        });
    });
}

/// Titles with a line of text each, using the full width of a card.
fn statements(ui: &mut egui::Ui, items: &[(&str, &str)]) {
    for (i, (title, body)) in items.iter().enumerate() {
        if i > 0 {
            divider(ui);
        }
        statement(ui, title, body);
    }
}

fn statement(ui: &mut egui::Ui, title: &str, body: &str) {
    ui.label(RichText::new(title).font(theme::medium(13.0)).color(FG));
    ui.label(
        RichText::new(body)
            .font(theme::regular(11.0))
            .color(FG_MUTED),
    );
}

/// The privacy statement, with a check mark per commitment.
fn privacy(ui: &mut egui::Ui, t: &Text) {
    for (i, (title, body)) in t.privacy.iter().enumerate() {
        if i > 0 {
            divider(ui);
        }
        ui.horizontal_top(|ui| {
            ui.add(
                egui::Image::new(egui::include_image!("../assets/icons/check.svg"))
                    .tint(theme::SUCCESS)
                    .fit_to_exact_size(Vec2::splat(18.0)),
            );
            ui.add_space(4.0);
            ui.vertical(|ui| statement(ui, title, body));
        });
    }
}

/// How to dictate, with the keys drawn as keycaps. Words, not ⌃⌥ glyphs: neither Geist
/// nor egui's fallback fonts have those symbols.
fn usage(ui: &mut egui::Ui, t: &Text) {
    let text = |ui: &mut egui::Ui, s: &str| {
        ui.label(RichText::new(s).font(theme::regular(12.0)).color(FG_MUTED));
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        text(ui, t.hint_hold);
        keycap(ui, t.key_control);
        keycap(ui, t.key_option);
        keycap(ui, t.key_space);
        text(ui, t.hint_to_dictate);
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        text(ui, t.hint_press);
        keycap(ui, t.key_esc);
        text(ui, t.hint_to_discard);
    });
}

/// A key name drawn like a key on a keyboard.
fn keycap(ui: &mut egui::Ui, key: &str) {
    egui::Frame::new()
        .fill(theme::RAISED)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(key).font(theme::medium(11.0)).color(FG));
        });
}

fn header(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(egui::Image::new(&logo(ui.ctx())).fit_to_exact_size(Vec2::splat(32.0)));
        ui.add_space(4.0);
        ui.label(
            RichText::new("RAGNA Voice")
                .font(theme::semibold(17.0))
                .color(FG),
        );
    });
}

/// The app icon as a texture, created once per context.
fn logo(ctx: &egui::Context) -> egui::TextureHandle {
    const PX: u32 = 96;
    let id = egui::Id::unique("ragna-voice-logo");
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [PX as usize, PX as usize],
        &ragna_voice_icon::app_icon(PX),
    );
    let texture = ctx.load_texture("logo", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

fn card(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(theme::CARD_RADIUS))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui);
        });
    ui.add_space(16.0);
}

pub(crate) fn divider(ui: &mut egui::Ui) {
    ui.add_space(2.0);
    let rect = ui.available_rect_before_wrap();
    ui.painter()
        .hline(rect.x_range(), rect.top(), Stroke::new(1.0, LINE));
    ui.add_space(6.0);
}

/// Room kept free on the right of a row for its controls.
const TRAILING_WIDTH: f32 = 160.0;

/// A title and description on the left, `trailing` controls on the right.
pub(crate) fn row(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    row_with(ui, title, FG, description, |_| {}, trailing);
}

/// Like [`row`], with `below` drawn under the description (e.g. a link).
fn row_with(
    ui: &mut egui::Ui,
    title: &str,
    title_color: Color32,
    description: &str,
    below: impl FnOnce(&mut egui::Ui),
    trailing: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        let text_width = (ui.available_width() - TRAILING_WIDTH).max(120.0);
        ui.vertical(|ui| {
            ui.set_width(text_width);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(title)
                    .font(theme::medium(13.0))
                    .color(title_color),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(description)
                        .font(theme::regular(11.0))
                        .color(FG_MUTED),
                )
                .wrap(),
            );
            below(ui);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), trailing);
    });
}

/// A status label, tinted by `color`, with exactly a button's shape (height, corners,
/// padding, text size), so it lines up with buttons in the same column.
pub(crate) fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::medium(12.0), color);
    let padding = ui.spacing().button_padding.x;
    let size = egui::vec2(
        galley.size().x + 2.0 * padding,
        ui.spacing().interact_size.y,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(theme::RADIUS),
        color.gamma_multiply(0.14),
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
}

/// The one teal, filled button style: for the action that moves things forward.
pub(crate) fn primary(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    let button = egui::Button::new(RichText::new(text).color(theme::ON_ACCENT))
        .fill(theme::ACCENT)
        .corner_radius(CornerRadius::same(theme::RADIUS));
    ui.add_enabled(enabled, button).clicked()
}

/// Everything else: navy, so teal stays rare (brand: about 5% teal).
pub(crate) fn secondary(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(RichText::new(text).color(FG)))
        .clicked()
}

/// A quiet button with only an icon. `label` is its tooltip and accessible name.
pub(crate) fn icon_button(ui: &mut egui::Ui, icon: egui::ImageSource<'_>, label: &str) -> bool {
    let image = egui::Image::new(icon)
        .tint(FG_MUTED)
        .alt_text(label)
        .fit_to_exact_size(Vec2::splat(14.0));
    ui.add(egui::Button::image(image).frame_when_inactive(false))
        .on_hover_text(label)
        .clicked()
}

/// A small link with an arrow, for things that open outside the app.
fn external_link(ui: &mut egui::Ui, text: &str) -> bool {
    ui.scope(|ui| {
        // Only as high as the text, not a button.
        ui.spacing_mut().interact_size.y = 0.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let link = ui.link(RichText::new(text).font(theme::regular(11.0)));
            let icon = ui.add(
                egui::Image::new(egui::include_image!("../assets/icons/external-link.svg"))
                    .tint(theme::ACCENT)
                    .fit_to_exact_size(Vec2::splat(11.0))
                    .sense(Sense::click()),
            );
            link.clicked() || icon.clicked()
        })
        .inner
    })
    .inner
}

/// An iOS-style switch.
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = egui::vec2(30.0, 17.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, *on, ""));
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let track = if *on { theme::ACCENT } else { theme::NAVY_700 };
    let radius = rect.height() / 2.0;
    ui.painter().rect_filled(rect, radius, track);
    let x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), radius - 3.0, theme::NAVY_50);
    response
}

fn app_language_row(ui: &mut egui::Ui, t: &Text, locale: Locale, choice: &mut Choice) {
    row(ui, t.app_language, t.app_language_description, |ui| {
        egui::ComboBox::from_id_salt("app-language")
            .selected_text(choice.label(locale))
            .width(150.0)
            .show_ui(ui, |ui| {
                for option in Choice::ALL {
                    ui.selectable_value(choice, option, option.label(locale));
                }
            });
    });
}

fn language_row(
    ui: &mut egui::Ui,
    t: &Text,
    language: &mut Language,
    multilingual: bool,
    names: &[String],
) {
    let description = if multilingual {
        t.language_description
    } else {
        t.language_english_only
    };
    // AUTOMATIC isn't a real language, so macOS can't name it.
    let name = |option: &Language| -> String {
        if *option == lang::AUTOMATIC {
            return t.automatic.to_owned();
        }
        lang::LANGUAGES
            .iter()
            .position(|l| l == option)
            .and_then(|i| names.get(i))
            .cloned()
            .unwrap_or_else(|| option.name.to_owned())
    };
    row(ui, t.language, description, |ui| {
        let shown = if multilingual {
            *language
        } else {
            lang::ENGLISH
        };
        ui.add_enabled_ui(multilingual, |ui| {
            egui::ComboBox::from_id_salt("language")
                .selected_text(name(&shown))
                .width(150.0)
                .height(320.0)
                .show_ui(ui, |ui| {
                    for option in lang::LANGUAGES {
                        ui.selectable_value(language, *option, name(option));
                    }
                });
        });
    });
}

fn permission(
    ui: &mut egui::Ui,
    t: &Text,
    permission: Permission,
    status: Status,
    action: &mut Option<Action>,
) {
    let (title, description) = match permission {
        Permission::Microphone => (t.microphone, t.microphone_description),
        Permission::Accessibility => (t.accessibility, t.accessibility_description),
    };
    let granted = status == Status::Granted;
    let (mut open_settings, mut grant) = (false, false);
    row_with(
        ui,
        title,
        if granted { FG } else { theme::ERROR },
        description,
        |ui| {
            if granted {
                return;
            }
            open_settings = external_link(ui, t.open_system_settings);
        },
        |ui| {
            if granted {
                chip(ui, t.granted, theme::SUCCESS);
            } else {
                grant = primary(ui, t.grant, true);
                ui.add(
                    egui::Image::new(egui::include_image!("../assets/icons/triangle-alert.svg"))
                        .tint(theme::ERROR)
                        .fit_to_exact_size(Vec2::splat(16.0)),
                )
                .on_hover_text(t.not_granted);
            }
        },
    );
    if grant {
        *action = Some(Action::Permission(PermissionAction::Grant(permission)));
    } else if open_settings {
        *action = Some(Action::Permission(PermissionAction::OpenSettings(
            permission,
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(shape: &egui::Shape, out: &mut Vec<(egui::Rect, String)>) {
        match shape {
            egui::Shape::Text(text) => {
                out.push((text.visual_bounding_rect(), text.galley.text().to_owned()));
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }

    /// The texts Settings draws on `tab`, in drawing order, in a window of the app's size.
    fn texts(tab: Tab, locale: Locale) -> Vec<(egui::Rect, String)> {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let names: Vec<String> = lang::LANGUAGES.iter().map(|l| l.name.to_owned()).collect();
        let rows = [models::Row {
            model: &ragna_voice_models::BUNDLED,
            installed: true,
            active: true,
            downloading: None,
            bundled: true,
        }];
        let mut out = Vec::new();
        // Twice: egui settles sizes on the second frame.
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let mut view = View {
                    tab: &mut { tab },
                    locale,
                    app_language: &mut Choice::System,
                    microphone: Status::Granted,
                    accessibility: Status::Denied,
                    show_timer: &mut false,
                    language: &mut { lang::AUTOMATIC },
                    multilingual: true,
                    language_names: &names,
                    models: &rows,
                    downloading: false,
                    model_error: None,
                };
                show(ui, &mut view);
            });
            // Nothing is painted here, so the font textures go unused.
            output.textures_delta.clear();
            out.clear();
            for clipped in &output.shapes {
                collect(&clipped.shape, &mut out);
            }
        }
        out
    }

    #[test]
    fn general_starts_with_the_dictation_language() {
        for locale in [Locale::English, Locale::German] {
            let texts = texts(Tab::General, locale);
            assert_eq!(texts[Tab::ALL.len()].1, locale.text().language);
        }
    }

    #[test]
    fn every_tab_shows_its_content_within_the_window() {
        for locale in [Locale::English, Locale::German] {
            let t = locale.text();
            for (tab, expected) in [
                (Tab::General, t.language),
                (Tab::Interface, t.app_language),
                (Tab::Model, t.models_hint),
                (Tab::Permissions, t.accessibility),
                (Tab::Privacy, t.privacy[0].0),
                (Tab::About, t.engine),
                (Tab::About, env!("CARGO_PKG_VERSION")),
                (Tab::About, t.open_source_licences),
                (Tab::About, COPYRIGHT),
            ] {
                let texts = texts(tab, locale);
                assert!(texts.iter().any(|(_, s)| s == expected), "{tab:?}");
                for (rect, s) in &texts {
                    let right = if Tab::ALL.iter().any(|tab| tab.label(t) == s) {
                        SIDEBAR_WIDTH - 10.0
                    } else {
                        SIZE.x - 20.0
                    };
                    assert!(rect.right() <= right, "{locale:?} {tab:?}: {s} at {rect:?}");
                }
            }
        }
    }
}
