//! Where the islands go: side by side, the whole row in the middle of the screen, or in groups at both ends and in the middle.

use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// Three groups of islands: from the left end on, around the middle of the screen, and up to the right end. The middle one
/// steps aside when an end needs its place; what does not fit at all is one row.
pub fn spread<K: Copy>([left, mid, right]: [&[Item<K>]; 3], width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let taken = |v: &[Item<K>]| v.iter().map(|i| i.w + gap).sum::<f32>();
    let (l, m, r) = (taken(left), taken(mid), taken(right));
    if l + m + r - gap > width - margin * 2.0 {
        return row(&[left, mid, right].concat(), width, gap);
    }
    // Where the middle may begin: after the left group, and so that the right one still has its place.
    let (first, last) = (margin + l, width - margin + gap - r - m);
    let from = [margin, ((width - m + gap) / 2.0).round().min(last).max(first), width - margin + gap - r];
    let mut out = Vec::with_capacity(left.len() + mid.len() + right.len());
    for (group, mut x) in [left, mid, right].into_iter().zip(from) {
        for i in group {
            out.push(Placed { kind: i.kind, x, w: i.w });
            x += i.w + gap;
        }
    }
    out
}

/// Like `grow`, for islands with free space between them: only those in the way move, and as little as they have to.
pub fn grow_apart<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let old = row[at];
    let taken = |v: &[Placed<K>]| v.iter().map(|p| p.w + gap).sum::<f32>();
    // With room for everybody nobody has to leave.
    let (mut first, mut last) = (margin + taken(&row[..at]), width - margin - taken(&row[at + 1..]) - w);
    if first > last {
        (first, last) = (margin, (width - margin - w).max(margin));
    }
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(first, last), w, ..old };
    let mut out = vec![new];
    let mut end = new.x - gap;
    for p in row[..at].iter().rev() {
        let x = p.x.min(end - p.w);
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
        end = x - gap;
    }
    let mut start = new.x + new.w + gap;
    for p in &row[at + 1..] {
        let x = p.x.max(start);
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        start = x + p.w + gap;
    }
    out
}

/// Which of the three groups something dropped at `x` joins: the nearest. `spans` says from where to where each of them
/// goes; an empty one is as far away as the place it would have.
pub fn nearest_group(spans: [Option<(f32, f32)>; 3], x: f32, width: f32) -> usize {
    let far = |i: usize| {
        let (from, to) = spans[i].unwrap_or([(0.0, 0.0), (width / 2.0, width / 2.0), (width, width)][i]);
        (from - x).max(x - to).max(0.0)
    };
    (0..3).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(1)
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    fn at(v: &[Placed<char>]) -> Vec<(char, f32)> {
        v.iter().map(|p| (p.kind, p.x)).collect()
    }
    #[test]
    fn groups_stand_at_both_ends_and_in_the_middle() {
        let (s, p, a, c) = (it('s', 200.0), it('p', 200.0), it('a', 400.0), it('c', 100.0));
        let v = spread([&[s, c], &[a], &[p]], 2560.0, 8.0, 8.0);
        assert_eq!(at(&v), [('s', 8.0), ('c', 216.0), ('a', 1080.0), ('p', 2352.0)]);
        // Both ends keep the same distance to the edge, and the middle is the middle whatever stands beside it.
        assert_eq!(v[3].x + v[3].w, 2552.0);
        let v = spread([&[], &[p, a], &[]], 2560.0, 8.0, 8.0);
        assert_eq!((v[0].x, 2560.0 - v[1].x - v[1].w), (976.0, 976.0));
        assert_eq!(at(&spread([&[s], &[], &[p, c]], 1000.0, 8.0, 8.0)), [('s', 8.0), ('p', 684.0), ('c', 892.0)]);
        assert!(spread::<char>([&[], &[], &[]], 1000.0, 8.0, 8.0).is_empty());
    }
    #[test]
    fn the_middle_steps_aside_for_an_end() {
        let (s, a) = (it('s', 500.0), it('a', 300.0));
        assert_eq!(at(&spread([&[s], &[a], &[]], 1000.0, 8.0, 8.0)), [('s', 8.0), ('a', 516.0)]);
        assert_eq!(at(&spread([&[], &[a], &[s]], 1000.0, 8.0, 8.0)), [('a', 184.0), ('s', 492.0)]);
        // Exactly full, and one more unit than there is.
        let v = spread([&[s], &[a], &[it('p', 168.0)]], 1000.0, 8.0, 8.0);
        assert!(even(&v) && v[0].x == 8.0 && v[2].x + v[2].w == 992.0, "{v:?}");
        let v = spread([&[s], &[a], &[it('p', 169.0)]], 1000.0, 8.0, 8.0);
        assert!(even(&v) && v.len() == 3, "too full: one row, {v:?}");
    }
    #[test]
    fn groups_never_overlap_and_stay_on_the_screen() {
        for width in [1080.0, 1366.0, 1920.0, 2560.0] {
            for n in 0..64u32 {
                let w = |k: u32| 40.0 + (n * 37 + k * 53) as f32 % 190.0;
                let (l, m, r) = ([it('a', w(1)), it('b', w(2))], [it('c', w(3))], [it('d', w(4)), it('e', w(5))]);
                let v = spread([&l[..(n % 3) as usize], &m, &r[..(n / 3 % 3) as usize]], width, 8.0, 8.0);
                for who in v.iter().map(|p| p.kind) {
                    for (big, hold) in [(None, 0.0), (Some(384.0), 0.0), (Some(456.0), 0.5), (Some(640.0), 1.0)] {
                        let g = big.map_or(v.clone(), |b| grow_apart(&v, who, b, hold, width, 8.0, 8.0));
                        assert!(g.iter().any(|p| p.kind == who));
                        assert!(g.windows(2).all(|p| p[0].x + p[0].w + 8.0 <= p[1].x + 0.01), "{g:?} on {width}");
                        assert!(g[0].x >= 8.0 && g.last().unwrap().x + g.last().unwrap().w <= width - 8.0, "{g:?} on {width}");
                    }
                }
            }
        }
    }
    #[test]
    fn a_panel_at_an_end_moves_only_who_is_in_its_way() {
        let r = spread([&[it('s', 200.0)], &[it('a', 400.0)], &[it('p', 200.0)]], 2560.0, 8.0, 8.0);
        let p = grow_apart(&r, 'p', 384.0, 1.0, 2560.0, 8.0, 8.0);
        assert_eq!((p[0], p[1], p[2].x + p[2].w), (r[0], r[1], 2552.0), "it grows into the free space");
        let p = grow_apart(&r, 's', 384.0, 0.0, 2560.0, 8.0, 8.0);
        assert_eq!((p[0].x, p[1], p[2]), (8.0, r[1], r[2]));
        let p = grow_apart(&r, 's', 1200.0, 0.0, 2560.0, 8.0, 8.0);
        assert_eq!((p[0].x, p[1].x, p[2]), (8.0, 1216.0, r[2]), "the middle gives way, the other end stays");
        assert_eq!(grow_apart(&r, 'x', 900.0, 0.5, 2560.0, 8.0, 8.0), r, "nobody of that name");
    }
    #[test]
    fn a_dropped_island_joins_the_nearest_group() {
        let spans = [Some((8.0, 500.0)), Some((1100.0, 1460.0)), Some((2200.0, 2552.0))];
        for (x, group) in [(0.0, 0), (300.0, 0), (790.0, 0), (810.0, 1), (1280.0, 1), (1800.0, 1), (1840.0, 2), (2560.0, 2)] {
            assert_eq!(nearest_group(spans, x, 2560.0), group, "{x}");
        }
        // An end with nothing at it can still be reached.
        assert_eq!(nearest_group([None, Some((800.0, 1760.0)), None], 300.0, 2560.0), 0);
        assert_eq!(nearest_group([None, Some((800.0, 1760.0)), None], 700.0, 2560.0), 1);
        assert_eq!(nearest_group([None, Some((800.0, 1760.0)), None], 2300.0, 2560.0), 2);
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
