//! Alt+Tab: live pictures of every window, numbered, filtered by typing.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const PAD: f32 = 16.0;
const HEAD: f32 = 36.0;

/// Columns and tile size for `n` windows on this screen, favouring horizontal rows and large previews.
fn grid(n: usize, ctx: Ctx) -> (usize, f32, f32) {
    let n = n.max(1);
    let room = (ctx.w * 0.94 - 2.0 * PAD, ctx.h * 0.78 - 2.0 * PAD);
    let max_w = 480.0f32.min(room.0);
    let tile = |cols: usize| (room.0 / cols as f32).min(max_w).min((room.1 / n.div_ceil(cols) as f32 - HEAD) * 1.6);
    if n <= 8 && tile(n) >= 250.0 {
        let w = tile(n);
        return (n, w, w / 1.6 + HEAD);
    }
    if let Some(rows) = (1..=n).find(|&r| tile(n.div_ceil(r)) >= 240.0) {
        let cols = n.div_ceil(rows);
        let w = tile(cols);
        return (cols, w, w / 1.6 + HEAD);
    }
    let most = (1..=n.min(12)).map(tile).fold(0.0, f32::max);
    let cols = (1..=n.min(12)).filter(|c| tile(*c) > most - 0.5).max().unwrap_or(1);
    (cols, most, most / 1.6 + HEAD)
}

/// Column and row of the `i`th of `n` windows. A last row that is not full stands in the middle.
fn cell(i: usize, n: usize, cols: usize) -> (f32, f32) {
    let row = i / cols;
    let free = cols - (n - row * cols).min(cols);
    ((i % cols) as f32 + free as f32 / 2.0, row as f32)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = st.switch.len();
    let filter = if st.draft(Field::Filter).is_empty() { 0.0 } else { 40.0 };
    if n == 0 {
        return (380.0, 130.0 + filter);
    }
    let (cols, w, h) = grid(n, ctx);
    ((cols as f32 * w + 2.0 * PAD).max(260.0), n.div_ceil(cols) as f32 * h + 2.0 * PAD + filter)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if !st.draft(Field::Filter).is_empty() {
        let mut f = a.cut_top(34.0);
        a.cut_top(6.0);
        ui.p.icon(g::SEARCH, f.cut_left(28.0), 14.0, c.dim);
        ui.edit(f, Field::Filter, "", 14.0);
    }
    if st.switch.is_empty() {
        return ui.empty(a, g::WINDOW, tr("No windows"), if st.draft(Field::Filter).is_empty() { "" } else { tr("Nothing matches") });
    }
    let (cols, w, h) = grid(st.switch.len(), ui.ctx);
    let left = a.cx() - cols as f32 * w / 2.0;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let (x, y) = cell(i, st.switch.len(), cols);
        let r = rect(left + x * w, a.y + y * h, w, h).inset(4.0, 4.0);
        let on = i == st.selected;
        if on {
            ui.out.ring = Some((r, 16.0));
        }
        let s = ui.spot(r, &win.title, 16.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        s.glow = None;
        let mut t = rect(r.x + 10.0, r.y + 6.0, r.w - 14.0, 24.0);
        ui.picture(&IconRef::App(id.clone()), t.cut_left(20.0).center(19.0, 19.0));
        t.cut_left(8.0);
        if i < 9 {
            ui.center(&(i + 1).to_string(), t.cut_right(18.0), 12.0, 600, c.faint);
        }
        ui.text(&win.title, t, 13.0, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        let shot = rect(r.x + 7.0, r.y + 34.0, r.w - 14.0, r.h - 41.0);
        ui.p.fill(shot, 11.0, c.card);
        if win.minimized {
            // The window manager keeps the last picture of it, which covers this. One that was never open has none.
            ui.picture(&IconRef::App(id), shot.center(48.0, 48.0));
        }
        ui.out.thumbs.push((*hwnd, shot));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimized_windows_have_a_picture_too() {
        use windows::Win32::System::WinRT::*;
        // The compositor wants one on its thread.
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        for (hwnd, minimized) in [(1, false), (2, true)] {
            st.wins.push(smooth_platform::wins::Win { hwnd, title: "Files".into(), aumid: String::new(), exe: String::new(), pid: 1, minimized, monitor: 0 });
            st.switch.push(hwnd);
        }
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let (w, h) = size(&st, ctx);
        let mut shown = vec![];
        let gfx = smooth_compose::Gfx::new().unwrap();
        gfx.offscreen(w.ceil() as u32, h.ceil() as u32, 1.0, |p| {
            p.inner(rect(0.0, 0.0, w, h), |p| {
                let mut ui = Ui::new(p, &st, ctx);
                draw(&mut ui);
                shown = ui.out.thumbs.iter().map(|t| t.0).collect();
            })
        })
        .unwrap();
        assert_eq!(shown, [1, 2]);
    }

    #[test]
    fn any_number_of_windows_fits_the_screen() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (2560.0, 1440.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            for n in 1..60 {
                let (cols, tw, th) = grid(n, ctx);
                assert!(cols as f32 * tw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * th + 2.0 * PAD <= h * 0.8, "{n} on {w}x{h}");
                assert!(tw > 40.0, "{n} on {w}x{h}: {tw}");
            }
        }
    }

    #[test]
    fn a_short_last_row_stands_in_the_middle() {
        let cells = |n, cols| (0..n).map(|i| cell(i, n, cols)).collect::<Vec<_>>();
        assert_eq!(cells(5, 3), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.5, 1.0), (1.5, 1.0)]);
        assert_eq!(cells(4, 2), [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        assert_eq!(cells(1, 1), [(0.0, 0.0)]);
    }

    #[test]
    fn wide_rather_than_tall() {
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let cols = |n| grid(n, ctx).0;
        assert_eq!((cols(1), cols(2), cols(3), cols(4), cols(5), cols(6)), (1, 2, 3, 4, 5, 6));
        assert!(grid(4, ctx).1 > 400.0);
    }
}
