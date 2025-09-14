use eframe::egui;
use std::time::{Duration, Instant};

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Rolling Texts - Teleprompter")
            .with_transparent(true), // Enable transparency
        ..Default::default()
    };

    eframe::run_native(
        "Rolling Texts",
        options,
        Box::new(|_cc| Box::new(RollingTextsApp::default())),
    )
}

struct RollingTextsApp {
    input_text: String,
    display_text: String,
    scroll_position: f32,
    scroll_speed: f32,
    is_running: bool,
    last_update: Option<Instant>,
    font_size: f32,
    show_controls: bool,
    fullscreen_mode: bool,
    transparent_background: bool,
}

impl Default for RollingTextsApp {
    fn default() -> Self {
        Self {
            input_text: String::new(),
            display_text: String::new(),
            scroll_position: 0.0,
            scroll_speed: 50.0,
            is_running: false,
            last_update: None,
            font_size: 36.0,
            show_controls: true,
            fullscreen_mode: false,
            transparent_background: false,
        }
    }
}

impl eframe::App for RollingTextsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set global transparency
        if self.transparent_background {
            let mut visuals = ctx.style().visuals.clone();
            visuals.window_fill = egui::Color32::TRANSPARENT;
            visuals.panel_fill = egui::Color32::TRANSPARENT;
            ctx.set_visuals(visuals);
            ctx.request_repaint();
        } else {
            let mut visuals = ctx.style().visuals.clone();
            visuals.window_fill = egui::Color32::BLACK;
            visuals.panel_fill = egui::Color32::BLACK;
            ctx.set_visuals(visuals);
        }
        // Handle keyboard shortcuts
        ctx.input(|i| {
            if i.key_pressed(egui::Key::F11) {
                self.fullscreen_mode = !self.fullscreen_mode;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen_mode));
            }
            if i.key_pressed(egui::Key::Tab) {
                self.show_controls = !self.show_controls;
            }
            if i.key_pressed(egui::Key::Space) {
                self.is_running = !self.is_running;
                if self.is_running {
                    self.last_update = Some(Instant::now());
                }
            }
            if i.key_pressed(egui::Key::R) {
                self.scroll_position = 0.0;
                self.is_running = false;
            }
            if i.key_pressed(egui::Key::T) {
                self.transparent_background = !self.transparent_background;
            }
        });

        // Update scroll position if running
        if self.is_running {
            let now = Instant::now();
            if let Some(last_update) = self.last_update {
                let delta_time = now.duration_since(last_update).as_secs_f32();
                self.scroll_position += self.scroll_speed * delta_time;
            }
            self.last_update = Some(now);

            // Continue updating for smooth animation
            ctx.request_repaint_after(Duration::from_millis(16)); // ~60 FPS
        }

        // Simplified control panel (only show if not hidden)
        if self.show_controls {
            egui::TopBottomPanel::top("control_panel")
                .resizable(false)
                .frame(if self.transparent_background {
                    egui::Frame::none().fill(egui::Color32::from_rgba_premultiplied(0, 0, 0, 180)) // Semi-transparent dark
                } else {
                    egui::Frame::default() // Default frame
                })
                .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Essential controls only
                    if ui.button("Load Text").clicked() {
                        self.display_text = self.input_text.clone();
                        self.scroll_position = 0.0;
                        println!("Loaded text: '{}'", self.display_text);
                    }

                    if ui.button(if self.is_running { "⏸ Stop" } else { "▶ Start" }).clicked() {
                        self.is_running = !self.is_running;
                        if self.is_running {
                            self.last_update = Some(Instant::now());
                        }
                    }

                    if ui.button("⏮ Reset").clicked() {
                        self.scroll_position = 0.0;
                        self.is_running = false;
                    }

                    ui.separator();
                    ui.label("Speed:");
                    ui.add(egui::Slider::new(&mut self.scroll_speed, 10.0..=200.0).suffix(""));

                    ui.label("Size:");
                    ui.add(egui::Slider::new(&mut self.font_size, 18.0..=72.0).suffix(""));

                    ui.separator();
                    if ui.button("⛶ Fullscreen (F11)").clicked() {
                        self.fullscreen_mode = !self.fullscreen_mode;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen_mode));
                    }

                    if ui.button(if self.transparent_background { "⬛ Opaque (T)" } else { "◯ Transparent (T)" }).clicked() {
                        self.transparent_background = !self.transparent_background;
                    }

                    if ui.button("Hide (Tab)").clicked() {
                        self.show_controls = false;
                    }
                });

                // Compact text input
                ui.add_sized(
                    [ui.available_width(), 60.0],
                    egui::TextEdit::multiline(&mut self.input_text)
                        .hint_text("Enter your text here... Shortcuts: Space=Start/Stop, R=Reset, T=Transparent, Tab=Hide Controls")
                );
            });
        }

        // Main display area
        egui::CentralPanel::default()
            .frame(if self.transparent_background {
                egui::Frame::none() // No frame for transparency
            } else {
                egui::Frame::default().fill(egui::Color32::BLACK) // Black frame for opaque mode
            })
            .show(ctx, |ui| {
            // Set text color
            ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);

            let rect = ui.available_rect_before_wrap();

            // Paint background only in opaque mode
            if !self.transparent_background {
                ui.painter().rect_filled(rect, 0.0, egui::Color32::BLACK);
            }

            // Create painter for text
            let painter = ui.painter();

            // Traditional teleprompter: start with first line visible, scroll upward
            let line_height = self.font_size + 15.0;
            let center_x = rect.center().x;

            // Display the text with large, readable font
            if !self.display_text.is_empty() {
                let lines: Vec<&str> = self.display_text.lines().collect();

                // Start with first line at center of viewport when scroll_position = 0
                // As scroll_position increases, text moves UP (traditional teleprompter)
                let start_y = rect.center().y - self.scroll_position;
                let mut text_y = start_y;

                for line in lines.iter() {
                    if !line.trim().is_empty() {
                        let galley = painter.layout_no_wrap(
                            line.to_string(),
                            egui::FontId::proportional(self.font_size),
                            egui::Color32::WHITE,
                        );

                        // Only paint if the text is visible in the viewport
                        if text_y > rect.top() - 50.0 && text_y < rect.bottom() + 50.0 {
                            let text_pos = egui::Pos2::new(center_x - galley.size().x / 2.0, text_y);

                            // Add text outline when in transparent mode for better visibility
                            if self.transparent_background {
                                // Draw text outline (black shadow)
                                for x_offset in [-1.0, 0.0, 1.0] {
                                    for y_offset in [-1.0, 0.0, 1.0] {
                                        if x_offset != 0.0 || y_offset != 0.0 {
                                            painter.galley(
                                                egui::Pos2::new(text_pos.x + x_offset, text_pos.y + y_offset),
                                                galley.clone(),
                                                egui::Color32::BLACK,
                                            );
                                        }
                                    }
                                }
                            }

                            // Draw main text
                            painter.galley(text_pos, galley, egui::Color32::WHITE);
                        }
                    }
                    text_y += line_height; // Next line is below current line
                }
            } else {
                // Show instructions when no text is loaded
                let instruction = "Enter text above and click 'Load Text' to begin";
                let galley = painter.layout_no_wrap(
                    instruction.to_string(),
                    egui::FontId::proportional(self.font_size),
                    egui::Color32::GRAY,
                );
                painter.galley(
                    egui::Pos2::new(center_x - galley.size().x / 2.0, rect.center().y),
                    galley,
                    egui::Color32::GRAY,
                );
            }

            // Show controls hint when hidden
            if !self.show_controls {
                let hint_text = "Press Tab to show controls | Space=Start/Stop | R=Reset | T=Transparent | F11=Fullscreen";
                let galley = painter.layout_no_wrap(
                    hint_text.to_string(),
                    egui::FontId::proportional(14.0),
                    egui::Color32::GRAY,
                );
                painter.galley(
                    egui::Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top() + 20.0),
                    galley,
                    egui::Color32::GRAY,
                );
            }

            // Add debug info
            if self.is_running && self.show_controls {
                let debug_text = format!("Scrolling... Position: {:.1}", self.scroll_position);
                let galley = painter.layout_no_wrap(
                    debug_text,
                    egui::FontId::proportional(12.0),
                    egui::Color32::YELLOW,
                );
                painter.galley(egui::Pos2::new(10.0, 10.0), galley, egui::Color32::YELLOW);
            }

            // Consume the entire rect so we get proper repaints
            ui.allocate_rect(rect, egui::Sense::hover());
        });
    }
}
