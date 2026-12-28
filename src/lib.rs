use horizon_mod_sdk::{Mod, Registration, game, render, storage, ui};

/// cores da barrinha, da esquerda para a direita
const CORES: [(&str, u32); 10] = [
    ("Branco", 0xFFFFFFFF),
    ("Vermelho", 0xFFFF3030),
    ("Laranja", 0xFFFF9020),
    ("Amarelo", 0xFFFFE030),
    ("Verde", 0xFF40E040),
    ("Ciano", 0xFF30E0E0),
    ("Azul", 0xFF3070FF),
    ("Roxo", 0xFFA040FF),
    ("Rosa", 0xFFFF60C0),
    ("Preto", 0xFF000000),
];

struct Outline {
    color: u32,
    width: u32,
}

fn read(key: &str) -> Option<u32> {
    String::from_utf8(storage::get(key)?).ok()?.parse().ok()
}

fn save(key: &str, value: u32) {
    if let Err(e) = storage::set(key, value.to_string().as_bytes()) {
        horizon_mod_sdk::warn(&e);
    }
}

impl Outline {
    fn color_label(&self) -> String {
        format!("Cor: {}", CORES[self.color as usize].0)
    }

    fn width_label(&self) -> String {
        format!("Grossura: {}", self.width)
    }

    fn page(&self) {
        let color = ui::WidgetV3::Slider(ui::SliderWidget {
            id: 0,
            label: self.color_label(),
            steps: 9,
            position: self.color,
        });
        let width = ui::WidgetV3::Slider(ui::SliderWidget {
            id: 1,
            label: self.width_label(),
            steps: 15,
            position: self.width - 1,
        });
        ui::set_settings_v3(&[color, width]);
        ui::set_resets(&[0, 1]);
    }
}

impl Mod for Outline {
    fn init() -> Result<(Self, Registration), String> {
        let m = Outline {
            color: read("color").unwrap_or(0).min(9),
            width: read("width").unwrap_or(3).clamp(1, 16),
        };
        m.page();
        Ok((m, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        let Some(h) = game::raycast(4.5) else {
            render::set_world_shapes(&[], &[]);
            return;
        };
        let (x, y, z) = (h.block_x as f64, h.block_y as f64, h.block_z as f64);
        let e = 0.003;
        let cube = render::WorldShape::Cuboid(render::WorldBox {
            min: render::WorldPos { x: x - e, y: y - e, z: z - e },
            max: render::WorldPos { x: x + 1.0 + e, y: y + 1.0 + e, z: z + 1.0 + e },
            color: CORES[self.color as usize].1,
            width: self.width as f32,
        });
        render::set_world_shapes(&[cube], &[]);
    }

    fn ui_settings_opened(&mut self) {
        self.page();
    }

    fn ui_select(&mut self, id: u32, row: u32) {
        let reset = row == u32::MAX;
        match id {
            0 => {
                self.color = if reset { 0 } else { row.min(9) };
                save("color", self.color);
                ui::set_slider(0, self.color, &self.color_label());
            }
            1 => {
                self.width = if reset { 3 } else { row.min(15) + 1 };
                save("width", self.width);
                ui::set_slider(1, self.width - 1, &self.width_label());
            }
            _ => {}
        }
    }
}

horizon_mod_sdk::export_mod!(Outline);
