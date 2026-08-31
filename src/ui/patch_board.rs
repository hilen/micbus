use hilen::{
    Event,
    dispatch::{on_main, sleep, spawn},
    refs::Weak,
    ui::{
        BLACK, Color, Container, DrawingView, FillRule, Label, LineCap, Paint, Point, Setup,
        Shadow, StrokeStyle, Touch, VectorPath, ViewData, ViewSubviews, ViewTouch, WHITE, view,
    },
};

use crate::{
    audio::{self, InputRoute, Routing},
    settings,
};

// one draft board is drawn on this fixed canvas, in points
const BOARD_W: f32 = 300.0;
const BOARD_H: f32 = 260.0;

// IN panel on the left, OUT panel on the right, cables between them
const IN_X: f32 = 8.0;
const IN_W: f32 = 150.0;
const OUT_X: f32 = 214.0;
const OUT_W: f32 = 78.0;
const PANEL_Y: f32 = 20.0;
const PANEL_H: f32 = 220.0;
const LED_X: f32 = 20.0;
const TOGGLE_X: f32 = 40.0;
const FADER_X: f32 = 56.0;
const FADER_W: f32 = 52.0;
const JACK_X: f32 = 130.0;
const SOCKET_X: f32 = 246.0;

#[derive(Clone, Copy)]
pub struct BoardStyle {
    pub name: &'static str,
    pub panel_top: &'static str,
    pub panel_bottom: &'static str,
    pub border: &'static str,
    pub corner: f32,
    pub label: &'static str,
    pub jack_ring: &'static str,
    pub jack_hole: &'static str,
    pub cable: &'static str,
    pub cable_outline: &'static str,
    pub cable_width: f32,
    pub sag: f32,
    pub knob: &'static str,
    pub knob_marker: &'static str,
    pub led_on: &'static str,
    pub led_off: &'static str,
    pub screw: &'static str,
}

impl Default for BoardStyle {
    fn default() -> Self {
        STYLES[0]
    }
}

const fn navy(name: &'static str, cable: &'static str, outline: &'static str) -> BoardStyle {
    BoardStyle {
        name,
        panel_top: "#1B2440",
        panel_bottom: "#131A30",
        border: "#0A0F20",
        corner: 8.0,
        label: "#7FD4FF",
        jack_ring: "#4A5F8F",
        jack_hole: "#080C18",
        cable,
        cable_outline: outline,
        cable_width: 4.0,
        sag: 35.0,
        knob: "#202A4A",
        knob_marker: cable,
        led_on: cable,
        led_off: "#28304E",
        screw: "#4A5F8F",
    }
}

const fn violet(name: &'static str, cable: &'static str, outline: &'static str) -> BoardStyle {
    BoardStyle {
        name,
        panel_top: "#241B3E",
        panel_bottom: "#1A1330",
        border: "#0F0A20",
        corner: 8.0,
        label: "#C9B8FF",
        jack_ring: "#5F4A8F",
        jack_hole: "#0A0818",
        cable,
        cable_outline: outline,
        cable_width: 4.0,
        sag: 35.0,
        knob: "#2A2050",
        knob_marker: cable,
        led_on: cable,
        led_off: "#2E2648",
        screw: "#5F4A8F",
    }
}

const fn indigo(name: &'static str, cable: &'static str, outline: &'static str) -> BoardStyle {
    BoardStyle {
        name,
        panel_top: "#202050",
        panel_bottom: "#181840",
        border: "#0E0E30",
        corner: 8.0,
        label: "#A8B8FF",
        jack_ring: "#5058A0",
        jack_hole: "#08081A",
        cable,
        cable_outline: outline,
        cable_width: 4.0,
        sag: 35.0,
        knob: "#252A60",
        knob_marker: cable,
        led_on: cable,
        led_off: "#2A3058",
        screw: "#5058A0",
    }
}

const fn deep(name: &'static str, cable: &'static str, outline: &'static str) -> BoardStyle {
    BoardStyle {
        name,
        panel_top: "#141B30",
        panel_bottom: "#0E1322",
        border: "#050810",
        corner: 8.0,
        label: "#6FA8D8",
        jack_ring: "#3A4A70",
        jack_hole: "#04060C",
        cable,
        cable_outline: outline,
        cable_width: 4.0,
        sag: 35.0,
        knob: "#182038",
        knob_marker: cable,
        led_on: cable,
        led_off: "#202840",
        screw: "#3A4A70",
    }
}

const fn twilight(name: &'static str, cable: &'static str, outline: &'static str) -> BoardStyle {
    BoardStyle {
        name,
        panel_top: "#1F1F44",
        panel_bottom: "#161634",
        border: "#0B0B24",
        corner: 8.0,
        label: "#B0B0F0",
        jack_ring: "#54548F",
        jack_hole: "#08081A",
        cable,
        cable_outline: outline,
        cable_width: 4.0,
        sag: 35.0,
        knob: "#24244E",
        knob_marker: cable,
        led_on: cable,
        led_off: "#2A2A50",
        screw: "#54548F",
    }
}

pub const STYLES: [BoardStyle; 23] = [
    navy("Navy neon", "#23E5D2", "#148F84"),
    navy("Navy sky", "#57B8FF", "#3578A8"),
    violet("Violet lime", "#C8FF5E", "#7FA836"),
    navy("Navy cyan", "#3DF2FF", "#26A0A8"),
    navy("Navy aqua", "#4DE8B8", "#309878"),
    navy("Navy azure", "#7AC8FF", "#4C84A8"),
    navy("Navy spring", "#8AFF7A", "#56A84C"),
    navy("Navy chartreuse", "#E2FF57", "#96A836"),
    indigo("Indigo teal", "#23E5D2", "#148F84"),
    indigo("Indigo sky", "#57B8FF", "#3578A8"),
    indigo("Indigo lime", "#C8FF5E", "#7FA836"),
    indigo("Indigo cyan", "#3DF2FF", "#26A0A8"),
    deep("Deep teal", "#23E5D2", "#148F84"),
    deep("Deep sky", "#57B8FF", "#3578A8"),
    deep("Deep lime", "#C8FF5E", "#7FA836"),
    deep("Deep mint", "#6BFFC8", "#3FA87E"),
    violet("Violet cyan", "#3DF2FF", "#26A0A8"),
    violet("Violet chartreuse", "#E2FF57", "#96A836"),
    violet("Violet mint", "#6BFFC8", "#3FA87E"),
    twilight("Twilight teal", "#23E5D2", "#148F84"),
    twilight("Twilight sky", "#57B8FF", "#3578A8"),
    twilight("Twilight lime", "#C8FF5E", "#7FA836"),
    twilight("Twilight periwinkle", "#8A9BFF", "#5864A8"),
];

struct Mic {
    name: String,
    y: f32,
}

enum Drag {
    Cable { row: usize, pos: Point },
    Fader { row: usize },
}

#[view]
pub struct PatchBoard {
    pub style: BoardStyle,
    pub changed: Event<()>,

    mics: Vec<Mic>,
    gains: Vec<f32>,
    peaks: Vec<f32>,
    out_level: f32,
    drag: Option<Drag>,

    #[init]
    in_panel: Container,
    out_panel: Container,
    static_canvas: DrawingView,
    dynamic_canvas: DrawingView,

    label_out: Label,
}

impl Setup for PatchBoard {
    fn setup(mut self: Weak<Self>) {
        self.place().size(BOARD_W, BOARD_H).center();

        self.style_panel(self.in_panel);
        self.style_panel(self.out_panel);
        self.in_panel.place().l(IN_X).t(PANEL_Y).size(IN_W, PANEL_H);
        self.out_panel
            .place()
            .l(OUT_X)
            .t(PANEL_Y)
            .size(OUT_W, PANEL_H);

        let names = audio::input_names();
        let count = names.len().max(1);
        let row_h = ((PANEL_H - 60.0) / count as f32).min(90.0);
        let first = PANEL_Y + 30.0 + row_h / 2.0;
        self.mics = names
            .iter()
            .enumerate()
            .map(|(index, name)| Mic {
                name: name.clone(),
                y: first + index as f32 * row_h,
            })
            .collect();
        self.peaks = vec![0.0; self.mics.len()];
        self.gains = self
            .mics
            .iter()
            .map(|mic| {
                let gain = settings::mic(&mic.name).gain;
                audio::set_gain(&mic.name, gain);
                gain
            })
            .collect();

        let rows: Vec<(String, f32)> = self.mics.iter().map(|m| (m.name.clone(), m.y)).collect();
        for (name, y) in &rows {
            self.setup_label(
                self.add_view::<Label>(),
                &name.to_uppercase(),
                16.0,
                y - 34.0,
            );
        }
        self.setup_label(self.label_out, "OUT MIC", OUT_X + 4.0, PANEL_Y - 16.0);

        self.static_canvas.place().back();
        self.dynamic_canvas.place().back();
        self.draw_static();
        self.redraw();

        self.enable_touch();
        self.touch().all.val(move |touch| self.on_touch(&touch));

        self.start_meter_loop();
    }
}

impl PatchBoard {
    pub fn routing(&self) -> Routing {
        Routing {
            inputs: self
                .mics
                .iter()
                .map(|mic| {
                    let saved = settings::mic(&mic.name);
                    InputRoute {
                        name: mic.name.clone(),
                        wired: saved.wired,
                        monitor: saved.monitor,
                    }
                })
                .collect(),
        }
    }

    fn style_panel(self: Weak<Self>, panel: Weak<Container>) {
        let style = self.style;
        panel
            .set_gradient(
                Color::from(style.panel_top),
                Color::from(style.panel_bottom),
            )
            .set_corner_radius(style.corner)
            .set_border_color(style.border)
            .set_border_width(1)
            .set_shadow(Shadow::default());
    }

    fn setup_label(self: Weak<Self>, label: Weak<Label>, text: &str, x: f32, y: f32) {
        label
            .set_text(text)
            .set_text_size(9)
            .set_text_color(self.style.label);
        label.place().l(x).t(y).size(134, 12);
    }

    fn row_at(&self, y: f32) -> Option<usize> {
        self.mics.iter().position(|mic| (mic.y - y).abs() < 28.0)
    }

    fn gain_for_x(x: f32) -> f32 {
        ((x - FADER_X) / FADER_W * 2.0).clamp(0.0, 2.0)
    }

    fn on_touch(mut self: Weak<Self>, touch: &Touch) {
        if touch.is_began() {
            let Some(row) = self.row_at(touch.position.y) else {
                return;
            };
            let x = touch.position.x;
            let name = self.mics[row].name.clone();
            let wired = settings::mic(&name).wired;
            if (x - TOGGLE_X).abs() < 13.0 {
                let mut saved = settings::mic(&name);
                saved.monitor = !saved.monitor;
                settings::set_mic(&name, saved);
                self.redraw();
                self.changed.trigger(());
            } else if (FADER_X - 8.0..FADER_X + FADER_W + 8.0).contains(&x) {
                self.drag = Some(Drag::Fader { row });
                self.drag_fader(row, x);
            } else if (x - JACK_X).abs() < 16.0 || ((x - SOCKET_X).abs() < 16.0 && wired) {
                self.drag = Some(Drag::Cable {
                    row,
                    pos: touch.position,
                });
                self.redraw();
            }
        } else if touch.is_moved() {
            match self.drag {
                Some(Drag::Fader { row }) => self.drag_fader(row, touch.position.x),
                Some(Drag::Cable { row, .. }) => {
                    self.drag = Some(Drag::Cable {
                        row,
                        pos: touch.position,
                    });
                    self.redraw();
                }
                None => {}
            }
        } else if touch.is_ended() {
            match self.drag.take() {
                Some(Drag::Fader { row }) => {
                    let name = self.mics[row].name.clone();
                    let mut saved = settings::mic(&name);
                    saved.gain = self.gains[row];
                    settings::set_mic(&name, saved);
                }
                Some(Drag::Cable { row, .. }) => {
                    let name = self.mics[row].name.clone();
                    let mut saved = settings::mic(&name);
                    saved.wired = touch.position.x > OUT_X - 12.0;
                    settings::set_mic(&name, saved);
                    self.redraw();
                    self.changed.trigger(());
                }
                None => {}
            }
        }
    }

    fn drag_fader(mut self: Weak<Self>, row: usize, x: f32) {
        let gain = Self::gain_for_x(x);
        self.gains[row] = gain;
        audio::set_gain(&self.mics[row].name, gain);
        self.redraw();
    }

    fn start_meter_loop(mut self: Weak<Self>) {
        spawn(async move {
            loop {
                sleep(0.05).await;
                on_main(move || {
                    if !self.is_ok() {
                        return;
                    }
                    let mut moved = false;
                    for row in 0..self.mics.len() {
                        let name = self.mics[row].name.clone();
                        let smoothed = audio::peak(&name).max(self.peaks[row] * 0.75);
                        if (smoothed - self.peaks[row]).abs() > 0.005 {
                            moved = true;
                        }
                        self.peaks[row] = smoothed;
                    }
                    let out = audio::out_peak().max(self.out_level * 0.75);
                    if (out - self.out_level).abs() > 0.005 {
                        moved = true;
                    }
                    self.out_level = out;
                    if moved {
                        self.redraw();
                    }
                });
            }
        });
    }

    // everything that never moves: panel bevels, screws, jack and
    // socket bodies, fader tracks, toggle wells
    fn draw_static(self: Weak<Self>) {
        let mut canvas = self.static_canvas;

        for (px, pw) in [(IN_X, IN_W), (OUT_X, OUT_W)] {
            canvas.add_stroke(
                &VectorPath::polyline([(px + 4.0, PANEL_Y + 2.5), (px + pw - 4.0, PANEL_Y + 2.5)]),
                WHITE.with_alpha(0.14),
                StrokeStyle::width(1.5).cap(LineCap::Round),
            );
            canvas.add_stroke(
                &VectorPath::polyline([
                    (px + 4.0, PANEL_Y + PANEL_H - 2.5),
                    (px + pw - 4.0, PANEL_Y + PANEL_H - 2.5),
                ]),
                BLACK.with_alpha(0.3),
                StrokeStyle::width(1.5).cap(LineCap::Round),
            );
        }

        for (index, (px, pw)) in [(IN_X, IN_W), (OUT_X, OUT_W)].into_iter().enumerate() {
            for (corner, (x, y)) in [
                (px + 11.0, PANEL_Y + 11.0),
                (px + pw - 11.0, PANEL_Y + 11.0),
                (px + 11.0, PANEL_Y + PANEL_H - 11.0),
                (px + pw - 11.0, PANEL_Y + PANEL_H - 11.0),
            ]
            .into_iter()
            .enumerate()
            {
                self.screw(canvas, x, y, 20.0 + (index * 4 + corner) as f32 * 37.0);
            }
        }

        let rows: Vec<f32> = self.mics.iter().map(|mic| mic.y).collect();
        for y in rows {
            self.jack(canvas, JACK_X, y);
            self.jack(canvas, SOCKET_X, y);
            self.fader_track(canvas, y);
            self.toggle_well(canvas, y);
        }
    }

    fn redraw(mut self: Weak<Self>) {
        self.dynamic_canvas.remove_all_paths();
        let canvas = self.dynamic_canvas;

        let rows: Vec<(String, f32)> = self.mics.iter().map(|m| (m.name.clone(), m.y)).collect();

        for (row, (name, y)) in rows.iter().enumerate() {
            let dragging = match self.drag {
                Some(Drag::Cable { row: drag_row, pos }) if drag_row == row => Some(pos),
                _ => None,
            };
            if let Some(pos) = dragging {
                self.cable(canvas, *y, pos, false);
            } else if settings::mic(name).wired {
                self.cable(canvas, *y, Point::new(SOCKET_X, *y), true);
            }
        }

        for (row, (name, y)) in rows.iter().enumerate() {
            let saved = settings::mic(name);
            self.lamp(canvas, LED_X, *y, self.peaks[row] > 0.02);
            self.toggle_lever(canvas, *y, saved.monitor);
            self.fader_cap(canvas, *y, self.gains[row]);
        }

        let level_y = PANEL_Y + PANEL_H - 18.0;
        let lit = (self.out_level * 6.0) as usize;
        for i in 0..5 {
            self.lamp(canvas, OUT_X + 15.0 + i as f32 * 12.0, level_y, i < lit);
        }
    }

    fn screw(self: Weak<Self>, mut canvas: Weak<DrawingView>, x: f32, y: f32, angle: f32) {
        let style = self.style;
        canvas.add_fill(
            &VectorPath::circle((x, y + 1.0), 6.0),
            Paint::radial(
                (x, y + 1.0),
                6.0,
                BLACK.with_alpha(0.45),
                BLACK.with_alpha(0.0),
            ),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 4.5),
            Paint::radial(
                (x - 1.3, y - 1.6),
                7.0,
                Color::from("#E8ECEF"),
                Color::from(style.screw),
            )
            .stop(Color::from(style.screw), 0.55)
            .grain(0.08),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 4.5),
            Paint::conic((x, y), 5.0, WHITE.with_alpha(0.0), WHITE.with_alpha(0.2)).grain(0.12),
            FillRule::NonZero,
        );
        canvas.add_stroke(
            &VectorPath::circle((x, y), 4.3),
            BLACK.with_alpha(0.4),
            StrokeStyle::width(0.8),
        );
        let (sin, cos) = angle.to_radians().sin_cos();
        canvas.add_stroke(
            &VectorPath::polyline([
                (x - 3.0 * cos, y - 3.0 * sin),
                (x + 3.0 * cos, y + 3.0 * sin),
            ]),
            BLACK.with_alpha(0.75),
            StrokeStyle::width(1.6).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &VectorPath::polyline([
                (x - 2.8 * cos, y - 2.8 * sin + 0.9),
                (x + 2.8 * cos, y + 2.8 * sin + 0.9),
            ]),
            WHITE.with_alpha(0.3),
            StrokeStyle::width(0.7).cap(LineCap::Round),
        );
    }

    fn lamp(self: Weak<Self>, mut canvas: Weak<DrawingView>, x: f32, y: f32, lit: bool) {
        let style = self.style;
        let color = Color::from(if lit { style.led_on } else { style.led_off });
        if lit {
            canvas.add_fill(
                &VectorPath::circle((x, y), 9.0),
                Paint::radial((x, y), 9.0, color.with_alpha(0.35), color.with_alpha(0.0)),
                FillRule::NonZero,
            );
        }
        canvas.add_fill(
            &VectorPath::circle((x, y + 0.6), 4.6),
            Paint::radial(
                (x, y + 0.6),
                4.6,
                BLACK.with_alpha(0.5),
                BLACK.with_alpha(0.0),
            ),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 3.9),
            Paint::linear(
                (x, y - 3.9),
                (x, y + 3.9),
                WHITE.with_alpha(0.35),
                BLACK.with_alpha(0.4),
            ),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 3.1),
            BLACK.with_alpha(0.65),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 2.7),
            Paint::radial((x - 0.7, y - 0.9), 4.2, WHITE, color).stop(color, 0.45),
            FillRule::NonZero,
        );
        if lit {
            canvas.add_stroke(
                &VectorPath::circle((x, y), 3.4),
                color.with_alpha(0.35),
                StrokeStyle::width(1.0),
            );
        }
    }

    fn toggle_well(self: Weak<Self>, mut canvas: Weak<DrawingView>, y: f32) {
        canvas.add_fill(
            &VectorPath::circle((TOGGLE_X, y), 7.5),
            Paint::linear(
                (TOGGLE_X, y - 7.5),
                (TOGGLE_X, y + 7.5),
                BLACK.with_alpha(0.7),
                WHITE.with_alpha(0.12),
            ),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((TOGGLE_X, y), 6.2),
            Paint::radial(
                (TOGGLE_X, y),
                6.2,
                Color::from("#05070C"),
                Color::from("#10141F"),
            ),
            FillRule::NonZero,
        );
    }

    fn toggle_lever(self: Weak<Self>, mut canvas: Weak<DrawingView>, y: f32, on: bool) {
        let style = self.style;
        let direction = if on { -1.0 } else { 1.0 };
        let tip_y = y + 11.0 * direction;
        canvas.add_stroke(
            &VectorPath::polyline([(TOGGLE_X + 1.0, y + 1.0), (TOGGLE_X + 1.0, tip_y + 1.0)]),
            BLACK.with_alpha(0.4),
            StrokeStyle::width(4.5).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &VectorPath::polyline([(TOGGLE_X, y), (TOGGLE_X, tip_y)]),
            Paint::linear(
                (TOGGLE_X - 2.0, 0.0),
                (TOGGLE_X + 2.0, 0.0),
                Color::from("#E9ECEF"),
                Color::from("#82898F"),
            ),
            StrokeStyle::width(4.0).cap(LineCap::Round),
        );
        let tip = if on {
            Color::from(style.led_on)
        } else {
            Color::from("#B9BFC5")
        };
        canvas.add_fill(
            &VectorPath::circle((TOGGLE_X, tip_y), 2.6),
            tip,
            FillRule::NonZero,
        );
        if on {
            canvas.add_fill(
                &VectorPath::circle((TOGGLE_X, tip_y), 5.5),
                Paint::radial(
                    (TOGGLE_X, tip_y),
                    5.5,
                    Color::from(style.led_on).with_alpha(0.35),
                    Color::from(style.led_on).with_alpha(0.0),
                ),
                FillRule::NonZero,
            );
        }
    }

    fn fader_track(self: Weak<Self>, mut canvas: Weak<DrawingView>, y: f32) {
        let left = FADER_X;
        let right = FADER_X + FADER_W;
        canvas.add_stroke(
            &VectorPath::polyline([(left, y), (right, y)]),
            Paint::linear(
                (0.0, y - 4.0),
                (0.0, y + 4.0),
                BLACK.with_alpha(0.75),
                WHITE.with_alpha(0.1),
            ),
            StrokeStyle::width(8.0).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &VectorPath::polyline([(left, y), (right, y)]),
            BLACK.with_alpha(0.85),
            StrokeStyle::width(2.5).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &VectorPath::polyline([(left + 1.0, y + 3.5), (right - 1.0, y + 3.5)]),
            WHITE.with_alpha(0.1),
            StrokeStyle::width(1.0).cap(LineCap::Round),
        );
    }

    fn fader_cap(self: Weak<Self>, mut canvas: Weak<DrawingView>, y: f32, gain: f32) {
        let style = self.style;
        let cx = FADER_X + (gain / 2.0).clamp(0.0, 1.0) * FADER_W;
        canvas.add_fill(
            &VectorPath::circle((cx, y + 2.0), 12.0),
            Paint::radial(
                (cx, y + 2.0),
                12.0,
                BLACK.with_alpha(0.4),
                BLACK.with_alpha(0.0),
            ),
            FillRule::NonZero,
        );
        let cap = VectorPath::polygon([
            (cx - 6.0, y - 10.0),
            (cx + 6.0, y - 10.0),
            (cx + 6.0, y + 10.0),
            (cx - 6.0, y + 10.0),
        ]);
        canvas.add_fill(
            &cap,
            Paint::linear(
                (cx, y - 10.0),
                (cx, y + 10.0),
                Color::from("#E9ECEF"),
                Color::from("#82898F"),
            )
            .stop(Color::from("#B9BFC5"), 0.45)
            .stop(Color::from("#6F767D"), 0.55)
            .grain(0.06),
            FillRule::NonZero,
        );
        canvas.add_stroke(&cap, BLACK.with_alpha(0.5), StrokeStyle::width(1.0));
        canvas.add_stroke(
            &VectorPath::polyline([(cx, y - 7.0), (cx, y + 7.0)]),
            Color::from(style.knob_marker),
            StrokeStyle::width(1.8).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &VectorPath::polyline([(cx + 1.4, y - 7.0), (cx + 1.4, y + 7.0)]),
            WHITE.with_alpha(0.3),
            StrokeStyle::width(0.7).cap(LineCap::Round),
        );
    }

    fn jack(self: Weak<Self>, mut canvas: Weak<DrawingView>, x: f32, y: f32) {
        let style = self.style;
        canvas.add_fill(
            &VectorPath::circle((x, y + 1.5), 13.0),
            Paint::radial(
                (x, y + 1.5),
                13.0,
                BLACK.with_alpha(0.45),
                BLACK.with_alpha(0.0),
            ),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 11.0),
            Paint::linear(
                (x, y - 11.0),
                (x, y + 11.0),
                Color::from("#F0F2F4"),
                Color::from(style.jack_ring),
            )
            .stop(Color::from(style.jack_ring), 0.4)
            .grain(0.05),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 11.0),
            Paint::conic((x, y), 6.0, WHITE.with_alpha(0.0), WHITE.with_alpha(0.22)).grain(0.12),
            FillRule::NonZero,
        );
        canvas.add_stroke(
            &VectorPath::circle((x, y), 10.6),
            BLACK.with_alpha(0.5),
            StrokeStyle::width(0.9),
        );
        canvas.add_fill(
            &VectorPath::circle((x, y + 0.3), 6.8),
            Paint::linear(
                (x, y - 6.5),
                (x, y + 6.8),
                BLACK.with_alpha(0.8),
                BLACK.with_alpha(0.35),
            ),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 4.6),
            Paint::radial((x, y), 4.6, Color::from(style.jack_hole), BLACK),
            FillRule::NonZero,
        );
        canvas.add_stroke(
            &VectorPath::arc((x, y), 9.3, -2.6, 1.4),
            WHITE.with_alpha(0.3),
            StrokeStyle::width(1.0).cap(LineCap::Round),
        );
    }

    fn plug(self: Weak<Self>, mut canvas: Weak<DrawingView>, x: f32, y: f32) {
        let style = self.style;
        canvas.add_fill(
            &VectorPath::circle((x, y), 4.2),
            Paint::linear(
                (x, y - 4.2),
                (x, y + 4.2),
                Color::from("#DDE1E5"),
                Color::from("#6B7178"),
            )
            .grain(0.05),
            FillRule::NonZero,
        );
        canvas.add_fill(
            &VectorPath::circle((x, y), 2.4),
            Paint::radial(
                (x - 0.6, y - 0.8),
                3.6,
                Color::from(style.cable),
                Color::from(style.cable_outline),
            ),
            FillRule::NonZero,
        );
        canvas.add_stroke(
            &VectorPath::circle((x, y), 4.0),
            BLACK.with_alpha(0.4),
            StrokeStyle::width(0.7),
        );
    }

    fn cable(self: Weak<Self>, mut canvas: Weak<DrawingView>, y: f32, end: Point, plugged: bool) {
        let style = self.style;
        let sag = (style.sag * 0.4).min(18.0) + (end.x - JACK_X).abs() * 0.05;
        let mid_x = (JACK_X + end.x) / 2.0;
        let mid_y = (y + end.y) / 2.0 + sag;
        let curve = |dy: f32| {
            VectorPath::builder()
                .move_to((JACK_X, y + dy))
                .cubic_to(
                    (mid_x - 20.0, mid_y + dy),
                    (mid_x + 20.0, mid_y + dy),
                    (end.x, end.y + dy),
                )
                .build()
        };
        canvas.add_stroke(
            &curve(3.0),
            BLACK.with_alpha(0.3),
            StrokeStyle::width(style.cable_width + 2.5).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &curve(0.0),
            Color::from(style.cable_outline),
            StrokeStyle::width(style.cable_width + 1.6).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &curve(0.0),
            Color::from(style.cable),
            StrokeStyle::width(style.cable_width).cap(LineCap::Round),
        );
        canvas.add_stroke(
            &curve(-style.cable_width * 0.22),
            WHITE.with_alpha(0.35),
            StrokeStyle::width(style.cable_width * 0.3).cap(LineCap::Round),
        );
        self.plug(canvas, JACK_X, y);
        if plugged {
            self.plug(canvas, end.x, end.y);
        }
    }
}
