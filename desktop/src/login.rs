use crate::api;
use crate::estado::EstadoRede;
use eframe::egui;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct TelaLogin {
    pub login_input: String,
    pub senha_input: String,
}

impl TelaLogin {
    pub fn desenhar(&mut self, ctx: &egui::Context, estado: &Arc<Mutex<EstadoRede>>) {
        egui::CentralPanel::default().show(ctx, |_ui| {});

        egui::Area::new(egui::Id::new("caixa_login_central"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::same(24.0))
                    .show(ui, |ui| {
                        let largura_campo = 260.0;
                        ui.set_width(largura_campo);

                        ui.vertical_centered(|ui| {
                            ui.heading("Acesso ao Rust ERP");
                        });

                        ui.add_space(16.0);

                        ui.label("Login:");
                        let r_user = ui.add(
                            egui::TextEdit::singleline(&mut self.login_input)
                                .desired_width(largura_campo),
                        );

                        ui.add_space(10.0);

                        ui.label("Senha:");
                        let r_pass = ui.add(
                            egui::TextEdit::singleline(&mut self.senha_input)
                                .password(true)
                                .desired_width(largura_campo),
                        );

                        let carregando = estado.lock().unwrap().carregando;
                        let apertou_enter = (r_user.lost_focus() || r_pass.lost_focus())
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));

                        ui.add_space(18.0);

                        if carregando {
                            ui.vertical_centered(|ui| {
                                ui.spinner();
                            });
                        } else if ui
                            .add_sized([largura_campo, 30.0], egui::Button::new("Entrar"))
                            .clicked()
                            || apertou_enter
                        {
                            api::enviar_login(
                                self.login_input.trim().to_string(),
                                self.senha_input.clone(),
                                Arc::clone(estado),
                                ctx.clone(),
                            );
                        }

                        if let Some(erro) = &estado.lock().unwrap().mensagem_erro {
                            ui.add_space(12.0);
                            ui.colored_label(egui::Color32::from_rgb(255, 100, 100), erro);
                        }
                    });
            });
    }
}
