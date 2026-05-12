use eframe::egui;
use gilrs::{Gilrs, Button, Axis};

struct ControllerApp {
    gilrs: Gilrs,
}

impl eframe::App for ControllerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Process all pending controller events
        while let Some(_) = self.gilrs.next_event() {}

        ui.heading("Controller Tester");
        ui.separator();

        let mut any_connected = false;

        for (id, gamepad) in self.gilrs.gamepads() {
            any_connected = true;
            ui.group(|ui| {
                ui.label(format!("Controller {:?}: {}", id, gamepad.name()));

                // Buttons
                ui.horizontal(|ui| {
                    ui.label("Buttons: ");
                    for btn in [Button::South, Button::East, Button::West, Button::North] {
                        let pressed = gamepad.is_pressed(btn);
                        if pressed {
                            ui.label(format!("[OK] {:?}", btn));
                        } else {
                            ui.label(format!("[  ] {:?}", btn));
                        }
                    }
                });

                // D-Pad
                ui.horizontal(|ui| {
                    ui.label("D-Pad: ");
                    for btn in [Button::DPadUp, Button::DPadDown, Button::DPadLeft, Button::DPadRight] {
                        let pressed = gamepad.is_pressed(btn);
                        ui.label(if pressed { "[OK]" } else { "[  ]" });
                        ui.small(format!("{:?}", btn));
                    }
                });

                // Axes (Sticks & Triggers)
                ui.horizontal(|ui| {
                    ui.label("Axes: ");
                    for ax in [
                        Axis::LeftStickX, Axis::LeftStickY,
                        Axis::RightStickX, Axis::RightStickY,
                        Axis::LeftZ, Axis::RightZ,
                    ] {
                        let val = gamepad.value(ax);
                        ui.label(format!("{:?}: {:.2}", ax, val));
                    }
                });
            });
        }

        if !any_connected {
            ui.label("No controllers detected. Plug one in and press any button.");
        }
    }
}

fn main() -> eframe::Result<()> {
    let gilrs = Gilrs::new().expect("Failed to initialize gamepad library");
    let options = eframe::NativeOptions::default();
    
    eframe::run_native(
        "Controller Tester",
        options,
        Box::new(|_cc| Ok(Box::new(ControllerApp { gilrs }))),
    )
}