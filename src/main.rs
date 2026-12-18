mod core;
mod vals;

use core::*;
//use std::{process::Output, result};
use vals::*;
use slt::{Border, Color, Context, KeyCode, TabsState, TextInputState};

fn main() -> std::io::Result<()> {
    let mut calc = Calc::new();
    slt::run(move |ui: &mut Context| calc.frame(ui))
}

struct Calc {
    feed: [TextInputState; Radix::EVERY.len()], 
    seen: [String; Radix::EVERY.len()], 
    opera: [TextInputState; Ops::EVERY.len()], 
    w_tabs: TabsState, 
    signed: bool, 
    auto_sync: bool, 
    source: Radix, 
    last_mode: Module, 
}

impl Calc {
    fn new() -> Self {
        let mut w_tabs = TabsState::new(Width::RULE.map(Width::label).to_vec());
        w_tabs.selected = vals::DEF_WIDTH_INDEX;
        let opera = std::array::from_fn(|i| {
            let mut field = TextInputState::with_placeholder("");
            field.set_value(vals::DEF_OPERANDS[i]);
            field
        });
        let mut calc = Self {
            feed: Radix::EVERY.map(|r| TextInputState::with_placeholder(r.label())), 
            seen: Default::default(), 
            opera, 
            w_tabs, 
            signed: vals::DEF_SIGNED, 
            auto_sync: vals::DEF_AUTO_SYNC, 
            source: Radix::Decimal,
            last_mode: Module { bwidth: Width::RULE[vals::DEF_WIDTH_INDEX], signed: vals::DEF_SIGNED }, 
        };
        let mode = calc.mode();
        calc.write_all(0, mode);
        calc
    }

    fn mode(&self) -> Module {
        let index = self.w_tabs.selected.min(Width::RULE.len() - 1);
        Module { bwidth: Width::RULE[index], signed: self.signed } 
    }

    fn frame(&mut self, ui: &mut Context) {
        if ui.key_code(KeyCode::Esc) {
            ui.quit();
        }
        let cols = column_widths(ui.width());
        ui.bordered(Border::Rounded).title("bincalc").px(1).col(|ui| {
            self.controls(ui);
            header_row(ui, &cols);
            self.input_row(ui, &cols);
            self.sync();
            for (i, &op) in Ops::EVERY.iter().enumerate() {
                self.op_row(ui, &cols, i, op);
            }
            self.status_line(ui);
        });
    }
    
    fn controls(&mut self, ui: &mut Context) {
        ui.container().gap(2).row(|ui| {
            ui.tabs(&mut self.w_tabs);
            ui.checkbox("signed", &mut self.signed);
            ui.checkbox("auto sync", &mut self.auto_sync);
            ui.spacer();
            ui.text("tab | esc ").fg(rgb(vals::DIMMED));
        });
    }

    fn input_row(&mut self, ui: &mut Context, cols: &[u32; 5]) {
        let source = self.source;
        ui.row(|ui| {
            cell(ui, vals::LABELS_WIDTH, "IN", vals::LABELS);
            for radix in Radix::EVERY {
                ui.container().w(cols[radix.indexed()]).col(|ui| {
                    ui.text_input(&mut self.feed[radix.indexed()]);
                });
            }
            let note = format!("src {}", source.label());
            cell(ui, cols[3], &note, vals::DIMMED);
        });
    }

    fn op_row(&mut self, ui: &mut Context, cols: &[u32; 5], i: usize, ops: Ops) {
        let mode = self.mode();
        let result = self.row_result(i, ops, mode);
        ui.row(|ui| {
            cell(ui, vals::LABELS_WIDTH, ops.label(), vals::LABELS);
            for radix in Radix::EVERY {
                let (text, color) = render_outcome(result, radix, mode);
                cell(ui, cols[radix.indexed()], &text, color);
            }
            ui.container().w(cols[3]).col(|ui| {
                ui.text_input(&mut self.opera[i]);
            });
        });
    }

    fn status_line(&self, ui: &mut Context) {
        let mode = self.mode();
        let sign = if mode.signed { "signed" } else { "unsigned" };
        let (state, color) = match self.current(mode) {
            None => ("".to_string(), vals::DIMMED), 
            Some(CalcOutput::WorkingValue(v)) => (format!("0x{}", core::format(v, Radix::Hexadecimal, mode)), vals::VALUES), 
            Some(CalcOutput::NaN) => ("NaN".to_string(), vals::NANVAL), 
            Some(CalcOutput::Inf { .. }) => (format!("INF {}", mode.bwidth.label()), vals::INFVAL), 
        };
        ui.row(|ui| {
            ui.text(&format!("{} {} : ", mode.bwidth.label(), sign)).fg(rgb(vals::DIMMED));
            ui.text(&state).fg(rgb(color));
        });
        ui.text("Inf (\u{21BB}), NaN \u{F7}0").fg(rgb(vals::DIMMED));
    }

    fn current(&self, mode: Module) -> Option<CalcOutput> {
        let text = &self.feed[self.source.indexed()].value;
        (!core::blanks(text)).then(|| core::handle_parsing(text, self.source, mode))
    }

    fn row_result(&self, i: usize, op: Ops, mode: Module) -> Option<CalcOutput> {
        let a = self.current(mode)?;
        let b_text = &self.opera[i].value;
        if core::blanks(b_text) {
            return None;
        }
        Some(core::combinator(op, a, core::handle_parsing_automatically(b_text, mode), mode))
    }

    fn sync(&mut self) {
        let mode = self.mode();
        if let Some(i) = (0..Radix::EVERY.len()).find(|&i| self.feed[i].value != self.seen[i]) {
            self.source = Radix::EVERY[i];
            self.seen[i].clone_from(&self.feed[i].value);
            if self.auto_sync {
                self.propogate(mode);
            }
        }
        if mode != self.last_mode {
            if let Some(CalcOutput::WorkingValue(v)) = self.current(self.last_mode) {
                let extended = self.last_mode.interpretor(v) as u64; // i128 -> lower 64 bits
                self.write_all(extended & mode.bwidth.masking(), mode);
            }
            self.last_mode = mode;
        }
    }

    fn propogate(&mut self, mode: Module) {
        let src = self.source;
        let text = self.feed[src.indexed()].value.clone();
        let new_text = |radix: Radix| -> Option<String> {
            if core::blanks(&text) {
                return Some(String::new());
            }
            match core::handle_parsing(&text, src, mode) {
                CalcOutput::WorkingValue(v) => Some(core::format(v, radix, mode)), 
                _ => None, 
            }
        };
        for radix in Radix::EVERY.into_iter().filter(|&r| r != src) {
            if let Some(t) = new_text(radix) {
                self.set_input(radix, &t);
            }
        }
    }

    fn write_all(&mut self, bits: u64, mode: Module) {
        for radix in Radix::EVERY {
            self.set_input(radix, &core::format(bits, radix, mode));
        }
    }

    fn set_input(&mut self, radix: Radix, text: &str) {
        self.feed[radix.indexed()].set_value(text);
        self.seen[radix.indexed()] = text.to_string();
    }

}

fn column_widths(total: u32) -> [u32; 5] {
    let inner = total.saturating_sub(vals::CHROME_WIDTH + vals::LABELS_WIDTH);
    let sum: u32 = vals::COLUMN_WEIGHTS.iter().sum();
    vals::COLUMN_WEIGHTS.map(|w| (inner * w / sum).max(vals::MIN_COLUMN_WIDTH))
}

fn header_row(ui: &mut Context, cols: &[u32; 5]) {
    ui.row(|ui| {
        cell(ui, vals::LABELS_WIDTH, "", vals::HEADER);
        for radix in Radix::EVERY {
            cell(ui, cols[radix.indexed()], radix.label(), vals::HEADER);
        }
        cell(ui, cols[3], "OPERA", vals::HEADER);
    });
}

fn render_outcome(res: Option<CalcOutput>, radix: Radix, mode: Module) -> (String, RGB) {
    match res {
        None =>("\u{2014}".to_string(), vals::DIMMED), // em dash??
        Some(CalcOutput::WorkingValue(v)) => (core::format(v, radix, mode), vals::VALUES), 
        Some(CalcOutput::NaN) => ("NaN".to_string(), vals::NANVAL), 
        Some(CalcOutput::Inf { .. }) if radix == Radix::Decimal => ("INF".to_string(), vals::INFVAL), 
        Some(CalcOutput::Inf { wrapped }) => {
            (format!("{}{}", vals::WRAP_MASK, core::format(wrapped, radix, mode)), vals::INFVAL)
        }
    }
}

fn cell(ui: &mut Context, width: u32, t: &str, color: RGB) {
    let fitted = fit_right(t, width.saturating_sub(1) as usize);
    ui.container().w(width).row(|ui| {
        ui.text(&fitted).fg(rgb(color));
    });
}

fn fit_right(t: &str, width: usize) -> String {
    let len = t.chars().count();
    if len <= width {
        return t.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let keep: String = t.chars().skip(len - (width - 1)).collect();
    format!("{}{keep}", vals::ELLIPSIS)
}

fn rgb((r, g, b): RGB) -> Color {
    Color::Rgb(r, b, g)
}

