use vstd::prelude::*;

verus! {

// Levels of a graph with weak + strict arcs (contract wfc D7): level(from) >= level(to), + 1 along
// a strict arc. A finder, so nothing is claimed of it: the gate's check reads its levels again, and
// a cycle only refuses.
pub struct EArc {
    pub from: usize,
    pub to: usize,
    pub strict: bool,
    pub tag: usize,  // what the caller knows the arc by
}

pub enum EFound {
    Levels(Vec<usize>),
    Cycle(
        Vec<usize>,
    ),  // positions of arcs, each one's end = the next one's start, >= 1 strict
}

fn filled(n: usize, x: usize) -> (v: Vec<usize>)
    ensures
        v@.len() == n,
{
    let mut v: Vec<usize> = Vec::with_capacity(n);
    while v.len() < n
        invariant
            v@.len() <= n,
        decreases n - v@.len(),
    {
        v.push(x);
    }
    v
}

fn read(v: &Vec<usize>, i: usize) -> usize {
    if i < v.len() {
        v[i]
    } else {
        usize::MAX
    }
}

fn write(v: &mut Vec<usize>, i: usize, x: usize)
    ensures
        final(v)@.len() == old(v)@.len(),
{
    if i < v.len() {
        v.set(i, x);
    }
}

fn succ(x: usize) -> usize {
    if x < usize::MAX {
        x + 1
    } else {
        x
    }
}

// The arcs by their start: those out of node a = arc[start[a]..start[a + 1]].
struct EFrom {
    start: Vec<usize>,
    arc: Vec<usize>,
}

fn by_start(n: usize, arcs: &Vec<EArc>) -> EFrom
    requires
        n < usize::MAX,
{
    let mut start = filled(n + 1, 0);
    let mut a = 0usize;
    while a < arcs.len()
        invariant
            a <= arcs@.len(),
        decreases arcs@.len() - a,
    {
        let x = arcs[a].from;
        if x < n {
            let c = read(&start, x + 1);
            write(&mut start, x + 1, succ(c));
        }
        a += 1;
    }
    let mut b = 0usize;
    while b < n
        invariant
            b <= n < usize::MAX,
        decreases n - b,
    {
        let c = read(&start, b).wrapping_add(read(&start, b + 1));
        write(&mut start, b + 1, c);
        b += 1;
    }
    let mut at = filled(n, 0);
    let mut b = 0usize;
    while b < n
        invariant
            b <= n,
        decreases n - b,
    {
        write(&mut at, b, read(&start, b));
        b += 1;
    }
    let mut arc = filled(arcs.len(), 0);
    let mut a = 0usize;
    while a < arcs.len()
        invariant
            a <= arcs@.len(),
        decreases arcs@.len() - a,
    {
        let x = arcs[a].from;
        let p = read(&at, x);
        write(&mut arc, p, a);
        write(&mut at, x, succ(p));
        a += 1;
    }
    EFrom { start, arc }
}

// One walk over the graph, depth first. A part = the nodes that reach each other; it closes once
// everything it reaches is closed.
struct EWalk {
    at: Vec<usize>,  // the next arc of the node to pass
    seen: Vec<usize>,  // the node's place in the order of first visits
    low: Vec<usize>,  // the least place of an open node it reaches
    part: Vec<usize>,  // set once its part closes
    level: Vec<usize>,
    open: Vec<usize>,  // the visited nodes whose part is not closed
    path: Vec<usize>,
    places: usize,
}

fn enter(w: &mut EWalk, x: usize) {
    let p = w.places;
    write(&mut w.seen, x, p);
    write(&mut w.low, x, p);
    w.places = succ(p);
    w.open.push(x);
    w.path.push(x);
}

fn lower(w: &mut EWalk, x: usize, p: usize) {
    if p < read(&w.low, x) {
        write(&mut w.low, x, p);
    }
}

// The part of node x = the open nodes from x on. Its level = the greatest behind its arcs, + 1
// along a strict one; the least strict arc inside it = the answer.
fn close(w: &mut EWalk, arcs: &Vec<EArc>, out: &EFrom, x: usize) -> (r: Option<usize>) {
    let id = read(&w.seen, x);
    let mut lo = w.open.len();
    let mut done = false;
    while lo > 0 && !done
        invariant
            lo <= w.open@.len(),
        decreases lo,
    {
        lo -= 1;
        let y = w.open[lo];
        write(&mut w.part, y, id);
        done = y == x;
    }
    let mut top = 0usize;
    let mut inside: Option<usize> = None;
    let mut i = lo;
    while i < w.open.len()
        decreases w.open@.len() - i,
    {
        let y = w.open[i];
        let hi = read(&out.start, succ(y));
        let mut p = read(&out.start, y);
        while p < hi && p < out.arc.len()
            decreases hi - p,
        {
            let a = out.arc[p];
            if a < arcs.len() {
                let e = &arcs[a];
                if read(&w.part, e.to) == id {
                    let least = match inside {
                        Some(b) => a < b,
                        None => true,
                    };
                    if e.strict && least {
                        inside = Some(a);
                    }
                } else {
                    let l = read(&w.level, e.to);
                    let l = if e.strict {
                        succ(l)
                    } else {
                        l
                    };
                    if l > top {
                        top = l;
                    }
                }
            }
            p += 1;
        }
        i += 1;
    }
    let mut left = w.open.len();
    while left > lo
        decreases left,
    {
        left -= 1;
        if let Some(y) = w.open.pop() {
            write(&mut w.level, y, top);
        }
    }
    inside
}

// Arc a + a shortest way from its end back to its start inside its part: a simple cycle.
fn around(n: usize, arcs: &Vec<EArc>, out: &EFrom, part: &Vec<usize>, a: usize) -> Vec<usize> {
    let mut cycle: Vec<usize> = Vec::new();
    if a >= arcs.len() {
        return cycle;
    }
    let first = arcs[a].to;
    let last = arcs[a].from;
    let id = read(part, first);
    let mut via = filled(n, usize::MAX);
    let mut queue: Vec<usize> = Vec::new();
    queue.push(first);
    let mut q = 0usize;
    let mut fuel = n;
    while q < queue.len() && fuel > 0 && first != last && read(&via, last) == usize::MAX
        invariant
            q <= queue@.len(),
        decreases fuel,
    {
        let x = queue[q];
        let hi = read(&out.start, succ(x));
        let mut p = read(&out.start, x);
        while p < hi && p < out.arc.len()
            invariant
                q < queue@.len(),
            decreases hi - p,
        {
            let b = out.arc[p];
            if b < arcs.len() {
                let y = arcs[b].to;
                if y != first && read(part, y) == id && read(&via, y) == usize::MAX {
                    write(&mut via, y, b);
                    queue.push(y);
                }
            }
            p += 1;
        }
        q += 1;
        fuel -= 1;
    }
    let mut back: Vec<usize> = Vec::new();
    let mut x = last;
    let mut fuel = n;
    while x != first && fuel > 0
        decreases fuel,
    {
        let b = read(&via, x);
        if b >= arcs.len() {
            return cycle;
        }
        back.push(b);
        x = arcs[b].from;
        fuel -= 1;
    }
    cycle.push(a);
    let mut left = back.len();
    while left > 0
        decreases left,
    {
        left -= 1;
        if let Some(b) = back.pop() {
            cycle.push(b);
        }
    }
    cycle
}

// One pass over nodes + arcs. `None` = too many of them.
pub fn levels(n: usize, arcs: &Vec<EArc>) -> (r: Option<EFound>) {
    if n >= usize::MAX - 1 {
        return None;
    }
    let out = by_start(n, arcs);
    let mut at = filled(n, 0);
    let mut b = 0usize;
    while b < n
        invariant
            b <= n,
        decreases n - b,
    {
        write(&mut at, b, read(&out.start, b));
        b += 1;
    }
    let mut w = EWalk {
        at,
        seen: filled(n, usize::MAX),
        low: filled(n, usize::MAX),
        part: filled(n, usize::MAX),
        level: filled(n, 0),
        open: Vec::new(),
        path: Vec::new(),
        places: 0,
    };
    let mut root = 0usize;
    // Each step passes one arc or leaves one node.
    let mut fuel = usize::MAX;
    while root < n
        invariant
            root <= n,
        decreases n - root,
    {
        if read(&w.seen, root) == usize::MAX {
            enter(&mut w, root);
        }
        while w.path.len() > 0 && fuel > 0
            decreases fuel,
        {
            fuel -= 1;
            let x = w.path[w.path.len() - 1];
            let p = read(&w.at, x);
            if p < read(&out.start, succ(x)) && p < out.arc.len() {
                write(&mut w.at, x, p + 1);
                let a = out.arc[p];
                if a < arcs.len() {
                    let y = arcs[a].to;
                    let place = read(&w.seen, y);
                    if y < n && place == usize::MAX {
                        enter(&mut w, y);
                    } else if read(&w.part, y) == usize::MAX {
                        lower(&mut w, x, place);
                    }
                }
            } else {
                let _ = w.path.pop();
                let least = read(&w.low, x);
                if least == read(&w.seen, x) {
                    if let Some(a) = close(&mut w, arcs, &out, x) {
                        return Some(EFound::Cycle(around(n, arcs, &out, &w.part, a)));
                    }
                }
                if w.path.len() > 0 {
                    let y = w.path[w.path.len() - 1];
                    lower(&mut w, y, least);
                }
            }
        }
        root += 1;
    }
    if w.path.len() > 0 {
        return None;
    }
    Some(EFound::Levels(w.level))
}

} // verus!
