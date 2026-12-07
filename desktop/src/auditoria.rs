use crate::api;
use crate::estado::EstadoRede;
use eframe::egui;
use std::sync::{Arc, Mutex};

pub fn desenhar(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    estado: &Arc<Mutex<EstadoRede>>,
) {
    ui.horizontal(|ui| {
        ui.heading("Trilha de Auditoria do Sistema");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("🔄 Atualizar").clicked() {
                api::buscar_auditoria(Arc::clone(estado), ctx.clone());
            }
        });
    });
    ui.add_space(8.0);

    let logs = estado.lock().unwrap().logs_auditoria.clone();
    egui::ScrollArea::vertical().show(ui, |ui| {
        for log in logs {
            ui.horizontal(|ui| {
                ui.weak(&log.data_hora);
                ui.label(format!("[IP: {}]", log.ip_origem));

                let cor_acao = match log.acao.as_str() {
                    "LOGIN" => egui::Color32::from_rgb(100, 220, 120),
                    "LOGOUT" => egui::Color32::from_rgb(180, 180, 180),
                    "CADASTRO" => egui::Color32::from_rgb(100, 180, 255),
                    "ALTERACAO" => egui::Color32::from_rgb(255, 200, 90),
                    "EXCLUSAO" | "FALHA_LOGIN" => egui::Color32::from_rgb(255, 100, 100),
                    _ => egui::Color32::WHITE,
                };

                ui.colored_label(cor_acao, format!("[{}]", log.acao));
                ui.label(&log.observacao);
            });
            ui.separator();
        }
    });
}
