use eframe::egui;

#[derive(Default)]
struct DtcApp {
    input: String,
    output: String,
    key: String,
}

impl eframe::App for DtcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Double Transposition Cipher (dtc)");
            });
        });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.heading("Encrypt / Decrypt");
            ui.label("Input");
            ui.text_edit_multiline(&mut self.input);

            ui.label("Key");
            ui.text_edit_singleline(&mut self.key);

            ui.horizontal(|ui| {
                if ui.button("Encrypt").clicked() {
                    // Placeholder: call into dtc-core for real encryption
                    self.output = format!("encrypted({}) with key={}", self.input, self.key);
                }
                if ui.button("Decrypt").clicked() {
                    self.output = format!("decrypted({}) with key={}", self.input, self.key);
                }
            });

            ui.label("Output");
            ui.text_edit_multiline(&mut self.output);
        });
    }
}

fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "dtc-egui",
        options,
        Box::new(|_cc| Ok(Box::new(DtcApp::default()))),
    );
}
