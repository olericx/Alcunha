use eframe::egui::{self, Color32, Rounding, Stroke, Visuals};

#[derive(PartialEq, Clone, Copy)]
pub enum TemaSistema {
    Escuro,
    Claro,
    AzulNoturno,
}

impl TemaSistema {
    pub fn para_codigo(&self) -> &'static str {
        match self {
            TemaSistema::Escuro => "escuro",
            TemaSistema::Claro => "claro",
            TemaSistema::AzulNoturno => "azul_noturno",
        }
    }

    pub fn de_codigo(codigo: &str) -> Self {
        match codigo {
            "escuro" => TemaSistema::Escuro,
            "claro" => TemaSistema::Claro,
            _ => TemaSistema::AzulNoturno,
        }
    }

    pub fn nome(&self) -> &'static str {
        match self {
            TemaSistema::Escuro => "🌙 Escuro",
            TemaSistema::Claro => "☀ Claro",
            TemaSistema::AzulNoturno => "🌊 Azul Noturno",
        }
    }

    pub fn aplicar(&self, ctx: &egui::Context) {
        let mut visuals = match self {
            TemaSistema::Escuro => Visuals::dark(),
            TemaSistema::Claro => Visuals::light(),
            TemaSistema::AzulNoturno => {
                let mut v = Visuals::dark();
                v.panel_fill = Color32::from_rgb(15, 23, 42);
                v.window_fill = Color32::from_rgb(30, 41, 59);
                v.faint_bg_color = Color32::from_rgb(22, 32, 50);
                v.extreme_bg_color = Color32::from_rgb(10, 15, 28);
                v.selection.bg_fill = Color32::from_rgb(37, 99, 235);
                v
            }
        };

        visuals.widgets.inactive.rounding = Rounding::same(6.0);
        visuals.widgets.hovered.rounding = Rounding::same(6.0);
        visuals.widgets.active.rounding = Rounding::same(6.0);

        if *self == TemaSistema::AzulNoturno {
            visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(51, 65, 85));
        }

        ctx.set_visuals(visuals);
    }
}
