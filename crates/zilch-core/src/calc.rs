//! The calculator (`xc`; the original's `CALC.BND`, documented only in
//! `WOOD/NEW.DOC:352-372`): RPN with four registers X, Y, Z and T and one
//! memory, X shown on the message line. Values are kept until Zilch exits.
//! Double precision here; VAX single precision in the original.

use crate::bindings::Mode;
use crate::commands::CommandResult;
use crate::editor::Editor;
use crate::keys::Key;
use crate::requests::Request;

#[derive(Clone, Debug)]
pub struct Calc {
    x: f64,
    y: f64,
    z: f64,
    t: f64,
    m: f64,
    /// 1 while a number is being typed; 2 just after Enter or clear, when
    /// the next digit doesn't lift the stack; 0 otherwise.
    state: u8,
    /// The number as typed so far.
    entry: String,
    error: bool,
    pub(crate) return_mode: Mode,
}

impl Default for Calc {
    fn default() -> Self {
        Calc {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            t: 0.0,
            m: 0.0,
            state: 2,
            entry: String::new(),
            error: false,
            return_mode: Mode::Control,
        }
    }
}

impl Calc {
    /// The message line: `Calc>`, `*` if the memory isn't 0, then X.
    pub fn display(&self) -> String {
        let star = if self.m != 0.0 { '*' } else { ' ' };
        let x = if self.error {
            "Error - clear".to_string()
        } else if self.state == 1 {
            self.entry.clone()
        } else {
            format_number(self.x)
        };
        format!("Calc>{star} {x}")
    }

    fn lift(&mut self) {
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
    }

    fn drop_stack(&mut self) {
        self.y = self.z;
        self.z = self.t;
    }
}

/// Up to 12 significant digits, without trailing zeros.
pub fn format_number(x: f64) -> String {
    if !x.is_finite() {
        return x.to_string();
    }
    if x == x.trunc() && x.abs() < 1e15 {
        return format!("{}", x as i64);
    }
    let a = x.abs();
    if !(1e-6..1e15).contains(&a) {
        let s = format!("{x:.11e}");
        let (mantissa, exp) = s.split_once('e').unwrap_or((&s, "0"));
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        return format!("{mantissa}e{exp}");
    }
    let digits = 11 - a.log10().floor() as i32;
    let s = format!("{x:.*}", digits.max(0) as usize);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

impl Editor {
    fn calc_error(&mut self) {
        self.calc.error = true;
        self.request(Request::Bell);
    }

    /// Runs a key that changes X, unless an error is showing.
    fn calc_op(&mut self, f: impl FnOnce(&mut Calc) -> bool) -> CommandResult {
        if self.calc.error {
            self.request(Request::Bell);
            return Ok(());
        }
        if !f(&mut self.calc) || !self.calc.x.is_finite() {
            self.calc_error();
        }
        Ok(())
    }

    pub(crate) fn calc_display(&self) -> String {
        self.calc.display()
    }
}

/// `xc`
pub fn enter_calc_mode(e: &mut Editor) -> CommandResult {
    e.calc.return_mode = e.mode();
    e.set_mode(Mode::Calc);
    Ok(())
}

/// `^Q`, `` ` ``, Esc: an error showing clears X.
pub fn calc_exit(e: &mut Editor) -> CommandResult {
    let c = &mut e.calc;
    if c.error {
        (c.x, c.state, c.error) = (0.0, 2, false);
    }
    if c.state == 1 {
        c.state = 0;
    }
    let mode = c.return_mode;
    e.set_mode(mode);
    Ok(())
}

/// `c`
pub fn calc_clear(e: &mut Editor) -> CommandResult {
    let c = &mut e.calc;
    (c.x, c.state, c.error) = (0.0, 2, false);
    Ok(())
}

/// `0`-`9` and `.`
pub fn calc_digit(e: &mut Editor) -> CommandResult {
    let Key::Char(d) = e.last_key() else {
        return Ok(());
    };
    e.calc_op(|c| {
        if c.state == 0 {
            c.lift();
        }
        if c.state != 1 {
            c.entry.clear();
        }
        if d == '.' {
            if c.entry.contains('.') {
                return true;
            }
            if c.entry.is_empty() || c.entry == "-" {
                c.entry.push('0');
            }
        }
        c.entry.push(d);
        c.x = c.entry.parse().unwrap_or(0.0);
        c.state = 1;
        true
    })
}

/// Return: lifts the stack; the next digit starts a new X.
pub fn calc_enter(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        c.lift();
        c.state = if c.state == 1 { 2 } else { 0 };
        true
    })
}

/// `~`: changes the sign of X.
pub fn calc_chs(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        c.x = -c.x;
        if c.state == 1 {
            c.entry = match c.entry.strip_prefix('-') {
                Some(rest) => rest.to_string(),
                None => format!("-{}", c.entry),
            };
        }
        true
    })
}

fn binary(e: &mut Editor, f: fn(f64, f64) -> Option<f64>) -> CommandResult {
    e.calc_op(|c| {
        let Some(r) = f(c.y, c.x) else {
            return false;
        };
        c.x = r;
        c.drop_stack();
        c.state = 0;
        true
    })
}

/// `+`
pub fn calc_plus(e: &mut Editor) -> CommandResult {
    binary(e, |y, x| Some(y + x))
}

/// `-`
pub fn calc_minus(e: &mut Editor) -> CommandResult {
    binary(e, |y, x| Some(y - x))
}

/// `*`
pub fn calc_mult(e: &mut Editor) -> CommandResult {
    binary(e, |y, x| Some(y * x))
}

/// `/`: an error if X is (nearly) 0.
pub fn calc_divide(e: &mut Editor) -> CommandResult {
    binary(e, |y, x| (x.abs() >= 1e-10).then_some(y / x))
}

/// `i`: 1/X.
pub fn calc_invert(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        if c.x.abs() < 1e-10 {
            return false;
        }
        c.x = 1.0 / c.x;
        c.state = 0;
        true
    })
}

/// `s`: X to the memory.
pub fn calc_store(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        c.m = c.x;
        true
    })
}

/// `m`: the memory to X.
pub fn calc_recall(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        if c.state != 2 {
            c.lift();
        }
        c.x = c.m;
        c.state = 0;
        true
    })
}

/// `w`: swaps X and Y.
pub fn calc_switch(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        std::mem::swap(&mut c.x, &mut c.y);
        c.state = 0;
        true
    })
}

/// `r`: rolls the stack down.
pub fn calc_roll_down(e: &mut Editor) -> CommandResult {
    e.calc_op(|c| {
        let x = c.x;
        (c.x, c.y, c.z, c.t) = (c.y, c.z, c.t, x);
        c.state = 0;
        true
    })
}

#[cfg(test)]
mod tests {
    use super::format_number;

    #[test]
    fn numbers() {
        assert_eq!(format_number(42.0), "42");
        assert_eq!(format_number(-3.0), "-3");
        assert_eq!(format_number(0.1 + 0.2), "0.3");
        assert_eq!(format_number(1.0 / 3.0), "0.333333333333");
        assert_eq!(format_number(2.0 / 3.0 * 1000.0), "666.666666667");
        assert_eq!(format_number(1e20), "1e20");
        assert_eq!(format_number(1.5e-9), "1.5e-9");
    }
}
