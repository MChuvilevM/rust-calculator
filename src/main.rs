#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calculator;

use calculator::{calculate, Operation};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, LayerId, Order, Pos2, Rect, RichText,
    Sense, Stroke, StrokeKind, Vec2,
};
use std::f32::consts::TAU;

const BACKGROUND: Color32 = Color32::from_rgb(7, 10, 24);
const PANEL: Color32 = Color32::from_rgb(12, 19, 37);
const CYAN: Color32 = Color32::from_rgb(51, 232, 255);
const PINK: Color32 = Color32::from_rgb(255, 63, 174);
const PURPLE: Color32 = Color32::from_rgb(155, 91, 255);
const TEXT: Color32 = Color32::from_rgb(239, 247, 255);
const MUTED: Color32 = Color32::from_rgb(111, 137, 163);

const KEYS: [&str; 20] = [
    "AC", "±", "%", "÷",
    "7", "8", "9", "×",
    "4", "5", "6", "−",
    "1", "2", "3", "+",
    "⌫", "0", ".", "=",
];

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NEON SKULL // CALCULATOR")
            .with_inner_size([500.0, 760.0])
            .with_min_inner_size([390.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Neon Skull Calculator",
        options,
        Box::new(|_creation_context| Ok(Box::new(CalculatorApp::default()))),
    )
}

struct Particle {
    position: Pos2,
    velocity: Vec2,
    life: f32,
    max_life: f32,
    size: f32,
    color: Color32,
}

struct Explosion {
    origin: Pos2,
    particles: Vec<Particle>,
    elapsed: f32,
}

impl Explosion {
    fn new(origin: Pos2) -> Self {
        let palette = [CYAN, PINK, PURPLE, Color32::WHITE, Color32::from_rgb(255, 176, 76)];
        let mut particles = Vec::with_capacity(64);

        for index in 0..64 {
            let seed = index as f32;
            let angle = seed / 64.0 * TAU + (seed % 5.0) * 0.035;
            let direction = Vec2::new(angle.cos(), angle.sin());
            let speed = 115.0 + ((index * 29) % 135) as f32;
            let life = 0.62 + ((index % 7) as f32 * 0.075);

            particles.push(Particle {
                position: origin + direction * 4.0,
                velocity: direction * speed,
                life,
                max_life: life,
                size: 1.8 + ((index % 4) as f32 * 0.8),
                color: palette[index % palette.len()],
            });
        }

        Self {
            origin,
            particles,
            elapsed: 0.0,
        }
    }
}

struct CalculatorApp {
    display: String,
    expression: String,
    stored_value: Option<f64>,
    pending_operation: Option<Operation>,
    starts_new_number: bool,
    explosion: Option<Explosion>,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            display: "0".to_owned(),
            expression: String::new(),
            stored_value: None,
            pending_operation: None,
            starts_new_number: true,
            explosion: None,
        }
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        self.handle_keyboard(ctx);
        let delta = ctx.input(|input| input.unstable_dt).clamp(0.0, 0.05);
        self.update_explosion(delta);
        self.paint_background(ctx);
        self.show_calculator(ctx);
        self.paint_explosion(ctx);

        if self.explosion.is_some() {
            ctx.request_repaint();
        }
    }
}

impl CalculatorApp {
    fn apply_theme(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.window_fill = PANEL;
        style.visuals.widgets.inactive.corner_radius = CornerRadius::same(15);
        style.visuals.widgets.hovered.corner_radius = CornerRadius::same(15);
        style.visuals.widgets.active.corner_radius = CornerRadius::same(15);
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        ctx.set_style(style);
    }

    fn show_calculator(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let width = ui.available_width().min(430.0);
                let explosion_origin = ctx.screen_rect().center();

                ui.vertical_centered(|ui| {
                    ui.set_max_width(width);
                    ui.add_space(14.0);
                    self.draw_header(ui);
                    ui.add_space(20.0);
                    self.draw_display(ui, width);
                    ui.add_space(16.0);
                    self.draw_keypad(ui, width, explosion_origin);
                    ui.add_space(15.0);
                    ui.label(
                        RichText::new("☠   CALCULATE YOUR DESTINY   ☠")
                            .size(10.0)
                            .strong()
                            .color(MUTED),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("ENTER  =  DETONATE     •     ESC  =  RESET")
                            .size(9.0)
                            .color(Color32::from_rgb(65, 91, 119)),
                    );
                });
            });
    }

    fn draw_header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("NEON")
                        .size(16.0)
                        .strong()
                        .color(CYAN),
                );
                ui.label(
                    RichText::new("SKULL CALCULATOR")
                        .size(11.0)
                        .strong()
                        .color(TEXT),
                );
                ui.label(
                    RichText::new("CYBERPUNK EDITION  //  V.01")
                        .size(9.0)
                        .color(MUTED),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (skull_rect, _) =
                    ui.allocate_exact_size(Vec2::new(68.0, 66.0), Sense::hover());
                draw_skull(ui.painter(), skull_rect.center());
            });
        });
    }

    fn draw_display(&self, ui: &mut egui::Ui, width: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 138.0), Sense::hover());
        let painter = ui.painter();

        painter.rect_filled(rect, CornerRadius::same(22), PANEL);
        painter.rect_stroke(
            rect,
            CornerRadius::same(22),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(51, 232, 255, 95)),
            StrokeKind::Inside,
        );

        painter.text(
            rect.left_top() + Vec2::new(18.0, 26.0),
            Align2::LEFT_CENTER,
            if self.expression.is_empty() {
                "READY TO DETONATE"
            } else {
                &self.expression
            },
            FontId::proportional(12.0),
            CYAN,
        );

        painter.text(
            rect.right_top() + Vec2::new(-18.0, 26.0),
            Align2::RIGHT_CENTER,
            "OUTPUT // 01",
            FontId::proportional(9.0),
            MUTED,
        );

        let value_size = if self.display.len() > 11 {
            36.0
        } else if self.display.len() > 8 {
            43.0
        } else {
            54.0
        };

        painter.text(
            rect.right_bottom() + Vec2::new(-18.0, -27.0),
            Align2::RIGHT_BOTTOM,
            &self.display,
            FontId::proportional(value_size),
            TEXT,
        );

        painter.line_segment(
            [
                rect.left_bottom() + Vec2::new(18.0, -13.0),
                rect.right_bottom() + Vec2::new(-18.0, -13.0),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(51, 232, 255, 35)),
        );
    }

    fn draw_keypad(&mut self, ui: &mut egui::Ui, width: f32, explosion_origin: Pos2) {
        let button_width = ((width - 30.0) / 4.0).max(54.0);
        let mut clicked_key = None;

        egui::Grid::new("neon_skull_keypad")
            .num_columns(4)
            .spacing(Vec2::new(10.0, 10.0))
            .show(ui, |ui| {
                for (index, key) in KEYS.iter().enumerate() {
                    let (fill, border, text_color) = button_colors(key);
                    let font_size = if *key == "AC" || *key == "⌫" {
                        19.0
                    } else {
                        24.0
                    };

                    let button = egui::Button::new(
                        RichText::new(*key)
                            .size(font_size)
                            .strong()
                            .color(text_color),
                    )
                    .fill(fill)
                    .stroke(Stroke::new(if *key == "=" { 2.0 } else { 1.0 }, border));

                    let response =
                        ui.add_sized(Vec2::new(button_width, 62.0), button);
                    if response.clicked() {
                        clicked_key = Some(*key);
                    }

                    if index % 4 == 3 {
                        ui.end_row();
                    }
                }
            });

        if let Some(key) = clicked_key {
            self.press(key, explosion_origin);
        }
    }

    fn press(&mut self, key: &str, explosion_origin: Pos2) {
        match key {
            "AC" => self.reset(),
            "±" => {
                if let Ok(value) = self.display.parse::<f64>() {
                    self.display = format_number(-value);
                }
            }
            "%" => {
                if let Ok(value) = self.display.parse::<f64>() {
                    self.display = format_number(value / 100.0);
                }
            }
            "." => self.input_decimal(),
            "⌫" => self.backspace(),
            "=" => self.evaluate(explosion_origin),
            _ => {
                if let Some(operation) = parse_button_operation(key) {
                    self.choose_operation(operation);
                } else if key.len() == 1 && key.chars().all(|character| character.is_ascii_digit()) {
                    self.input_digit(key);
                }
            }
        }
    }

    fn input_digit(&mut self, digit: &str) {
        if self.starts_new_number || self.display == "0" || self.display == "ERROR" {
            self.display = digit.to_owned();
            self.starts_new_number = false;
        } else if self.display.len() < 15 {
            self.display.push_str(digit);
        }
    }

    fn input_decimal(&mut self) {
        if self.starts_new_number || self.display == "ERROR" {
            self.display = "0.".to_owned();
            self.starts_new_number = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    fn choose_operation(&mut self, operation: Operation) {
        if !self.starts_new_number {
            if let (Some(left), Some(previous), Ok(right)) = (
                self.stored_value,
                self.pending_operation,
                self.display.parse::<f64>(),
            ) {
                match calculate(left, previous, right) {
                    Some(result) => self.display = format_number(result),
                    None => {
                        self.show_division_error();
                        return;
                    }
                }
            }
        }

        if let Ok(value) = self.display.parse::<f64>() {
            self.stored_value = Some(value);
            self.pending_operation = Some(operation);
            self.expression = format!("{} {}", self.display, operation_symbol(operation));
            self.starts_new_number = true;
        }
    }

    fn evaluate(&mut self, explosion_origin: Pos2) {
        let (Some(left), Some(operation), Ok(right)) = (
            self.stored_value,
            self.pending_operation,
            self.display.parse::<f64>(),
        ) else {
            return;
        };

        self.explosion = Some(Explosion::new(explosion_origin));
        self.expression = format!(
            "{} {} {} =",
            format_number(left),
            operation_symbol(operation),
            format_number(right)
        );

        match calculate(left, operation, right) {
            Some(result) => self.display = format_number(result),
            None => self.display = "ERROR".to_owned(),
        }

        self.stored_value = None;
        self.pending_operation = None;
        self.starts_new_number = true;
    }

    fn show_division_error(&mut self) {
        self.display = "ERROR".to_owned();
        self.expression = "DIVISION BY ZERO".to_owned();
        self.stored_value = None;
        self.pending_operation = None;
        self.starts_new_number = true;
    }

    fn reset(&mut self) {
        self.display = "0".to_owned();
        self.expression.clear();
        self.stored_value = None;
        self.pending_operation = None;
        self.starts_new_number = true;
        self.explosion = None;
    }

    fn backspace(&mut self) {
        if self.starts_new_number || self.display == "ERROR" {
            return;
        }

        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_owned();
            self.starts_new_number = true;
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|input| input.events.clone());
        let origin = ctx.screen_rect().center();

        for event in events {
            match event {
                egui::Event::Text(text) => {
                    for character in text.chars() {
                        match character {
                            '0'..='9' => self.input_digit(&character.to_string()),
                            '.' => self.input_decimal(),
                            '+' => self.choose_operation(Operation::Add),
                            '-' => self.choose_operation(Operation::Subtract),
                            '*' | 'x' | 'X' => self.choose_operation(Operation::Multiply),
                            '/' => self.choose_operation(Operation::Divide),
                            '%' => {
                                if let Ok(value) = self.display.parse::<f64>() {
                                    self.display = format_number(value / 100.0);
                                }
                            }
                            '=' => self.evaluate(origin),
                            _ => {}
                        }
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } => match key {
                    egui::Key::Enter => self.evaluate(origin),
                    egui::Key::Escape => self.reset(),
                    egui::Key::Backspace => self.backspace(),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn update_explosion(&mut self, delta: f32) {
        if let Some(explosion) = self.explosion.as_mut() {
            explosion.elapsed += delta;

            for particle in &mut explosion.particles {
                particle.position += particle.velocity * delta;
                particle.velocity.y += 115.0 * delta;
                particle.velocity *= 0.985;
                particle.life -= delta;
            }

            explosion.particles.retain(|particle| particle.life > 0.0);
        }

        let finished = self
            .explosion
            .as_ref()
            .is_some_and(|explosion| explosion.elapsed > 1.15 && explosion.particles.is_empty());

        if finished {
            self.explosion = None;
        }
    }

    fn paint_background(&self, ctx: &egui::Context) {
        let rect = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Background, Id::new("neon_bg")));

        painter.rect_filled(rect, CornerRadius::ZERO, BACKGROUND);
        painter.circle_filled(
            rect.left_top() + Vec2::new(25.0, 85.0),
            230.0,
            Color32::from_rgba_unmultiplied(0, 190, 255, 17),
        );
        painter.circle_filled(
            rect.right_bottom() + Vec2::new(-10.0, -40.0),
            250.0,
            Color32::from_rgba_unmultiplied(230, 25, 145, 15),
        );

        let grid_color = Color32::from_rgba_unmultiplied(63, 129, 164, 16);
        let mut x = rect.left();
        while x < rect.right() {
            painter.line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(1.0, grid_color),
            );
            x += 42.0;
        }

        let mut y = rect.top();
        while y < rect.bottom() {
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0, grid_color),
            );
            y += 42.0;
        }
    }

    fn paint_explosion(&self, ctx: &egui::Context) {
        let Some(explosion) = self.explosion.as_ref() else {
            return;
        };

        let painter = ctx.layer_painter(LayerId::new(
            Order::Foreground,
            Id::new("neon_explosion"),
        ));
        let progress = (explosion.elapsed / 1.0).clamp(0.0, 1.0);
        let ring_alpha = ((1.0 - progress) * 190.0) as u8;
        let ring_radius = 24.0 + explosion.elapsed * 285.0;

        painter.circle_stroke(
            explosion.origin,
            ring_radius,
            Stroke::new(
                3.0 * (1.0 - progress * 0.65),
                Color32::from_rgba_unmultiplied(51, 232, 255, ring_alpha),
            ),
        );
        painter.circle_stroke(
            explosion.origin,
            ring_radius * 0.68,
            Stroke::new(
                2.0 * (1.0 - progress),
                Color32::from_rgba_unmultiplied(255, 63, 174, ring_alpha),
            ),
        );

        if explosion.elapsed < 0.12 {
            let flash_alpha = ((1.0 - explosion.elapsed / 0.12) * 65.0) as u8;
            painter.circle_filled(
                explosion.origin,
                38.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, flash_alpha),
            );
        }

        for particle in &explosion.particles {
            let fade = (particle.life / particle.max_life).clamp(0.0, 1.0);
            let alpha = (fade * 255.0) as u8;
            let color = Color32::from_rgba_unmultiplied(
                particle.color.r(),
                particle.color.g(),
                particle.color.b(),
                alpha,
            );
            let tail = particle.position - particle.velocity.normalized() * particle.size * 3.5;

            painter.line_segment(
                [tail, particle.position],
                Stroke::new(particle.size * 0.9, color),
            );
            painter.circle_filled(particle.position, particle.size, color);
        }
    }
}

fn parse_button_operation(key: &str) -> Option<Operation> {
    match key {
        "+" => Some(Operation::Add),
        "−" => Some(Operation::Subtract),
        "×" => Some(Operation::Multiply),
        "÷" => Some(Operation::Divide),
        _ => None,
    }
}

fn operation_symbol(operation: Operation) -> &'static str {
    match operation {
        Operation::Add => "+",
        Operation::Subtract => "−",
        Operation::Multiply => "×",
        Operation::Divide => "÷",
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }

    if value.abs() < 1.0e12 && value.fract().abs() < 1.0e-9 {
        return format!("{value:.0}");
    }

    let formatted = format!("{value:.8}");
    formatted
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn button_colors(key: &str) -> (Color32, Color32, Color32) {
    match key {
        "=" => (
            Color32::from_rgb(139, 31, 103),
            PINK,
            Color32::WHITE,
        ),
        "+" | "−" | "×" | "÷" => (
            Color32::from_rgb(15, 54, 77),
            Color32::from_rgb(34, 189, 226),
            CYAN,
        ),
        "AC" | "±" | "%" => (
            Color32::from_rgb(15, 43, 58),
            Color32::from_rgb(30, 142, 173),
            CYAN,
        ),
        "⌫" => (
            Color32::from_rgb(58, 24, 49),
            Color32::from_rgb(174, 55, 128),
            PINK,
        ),
        _ => (
            Color32::from_rgb(19, 27, 46),
            Color32::from_rgb(52, 70, 96),
            TEXT,
        ),
    }
}

fn draw_skull(painter: &egui::Painter, center: Pos2) {
    let bone = Color32::from_rgb(221, 242, 247);
    let shadow = Color32::from_rgb(8, 17, 32);

    painter.circle_filled(
        center,
        32.0,
        Color32::from_rgba_unmultiplied(255, 63, 174, 28),
    );
    painter.circle_stroke(center, 29.0, Stroke::new(1.5, PINK));
    painter.circle_filled(center + Vec2::new(0.0, -5.0), 22.0, bone);

    let jaw = Rect::from_center_size(
        center + Vec2::new(0.0, 13.0),
        Vec2::new(30.0, 23.0),
    );
    painter.rect_filled(jaw, CornerRadius::same(7), bone);
    painter.rect_stroke(
        jaw,
        CornerRadius::same(7),
        Stroke::new(1.1, CYAN),
        StrokeKind::Inside,
    );

    painter.circle_filled(center + Vec2::new(-9.0, -4.0), 6.2, shadow);
    painter.circle_filled(center + Vec2::new(9.0, -4.0), 6.2, shadow);
    painter.circle_filled(center + Vec2::new(-9.0, -4.0), 2.0, PINK);
    painter.circle_filled(center + Vec2::new(9.0, -4.0), 2.0, CYAN);

    painter.line_segment(
        [
            center + Vec2::new(0.0, 3.0),
            center + Vec2::new(-3.0, 9.0),
        ],
        Stroke::new(2.0, shadow),
    );
    painter.line_segment(
        [
            center + Vec2::new(-7.0, 18.0),
            center + Vec2::new(7.0, 18.0),
        ],
        Stroke::new(1.1, Color32::from_rgb(112, 148, 162)),
    );

    for tooth in [-5.0, 0.0, 5.0] {
        painter.line_segment(
            [
                center + Vec2::new(tooth, 18.0),
                center + Vec2::new(tooth, 23.0),
            ],
            Stroke::new(1.0, Color32::from_rgb(112, 148, 162)),
        );
    }
}
