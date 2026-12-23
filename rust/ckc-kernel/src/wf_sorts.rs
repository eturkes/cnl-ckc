use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_item_valid, clause_valid, roots_valid};
use crate::k2_term::*;
use crate::mc_g1::{indicator_named, name_is};
use vstd::prelude::*;

verus! {

// --- the argument sorts of the schema (contract wfc D6), by letter: C 67 context, I 73 individual,
// V 86 vocabulary atom, S 83 integer, N 78 number-like, R 82 a record kept whole ---
pub open spec fn letters(i: int) -> Seq<u8> {
    if i == 2 || i == 7 || i == 17 {
        seq![67u8, 73u8, 86u8, 86u8]
    } else if i == 3 {
        seq![67u8, 73u8, 86u8, 78u8, 78u8]
    } else if i == 4 {
        seq![67u8, 73u8, 86u8]
    } else if i == 5 {
        seq![67u8, 73u8, 83u8, 73u8]
    } else if i == 6 || i == 12 {
        seq![67u8, 73u8, 86u8, 73u8]
    } else if i == 8 {
        seq![67u8, 67u8, 86u8]
    } else if i == 9 {
        seq![67u8, 73u8, 86u8, 73u8, 78u8, 73u8]
    } else if i == 10 {
        seq![67u8, 73u8, 73u8, 78u8]
    } else if i == 11 {
        seq![67u8, 73u8, 73u8, 73u8, 78u8]
    } else if i == 13 {
        seq![67u8, 73u8, 73u8, 78u8, 73u8, 73u8, 78u8]
    } else if i == 14 {
        seq![67u8, 73u8, 73u8]
    } else if i == 15 {
        seq![67u8, 73u8, 86u8, 86u8, 73u8]
    } else if i == 16 {
        seq![67u8, 73u8, 73u8, 73u8]
    } else if i == 18 {
        seq![67u8, 73u8, 78u8]
    } else if i == 19 {
        seq![86u8]
    } else if i == 21 {
        seq![78u8]
    } else {
        seq![82u8]
    }
}

// The one table of argument sorts. The shape law on a knowledge clause refuses alone, so it carries
// no claim; G3's `actual` rule on patient facts reads its I positions (`wf_patient`).
pub fn sorts_of(i: usize) -> (r: &'static [u8])
    ensures
        r@ == letters(i as int),
{
    let r: &'static [u8] = match i {
        2 | 7 | 17 => b"CIVV",
        3 => b"CIVNN",
        4 => b"CIV",
        5 => b"CISI",
        6 | 12 => b"CIVI",
        8 => b"CCV",
        9 => b"CIVINI",
        10 => b"CIIN",
        11 => b"CIIIN",
        13 => b"CIINIIN",
        14 => b"CII",
        15 => b"CIVVI",
        16 => b"CIII",
        18 => b"CIN",
        19 => b"V",
        21 => b"N",
        _ => b"R",
    };
    proof {
        reveal_byteslit(b"CIVV");
        reveal_byteslit(b"CIVNN");
        reveal_byteslit(b"CIV");
        reveal_byteslit(b"CISI");
        reveal_byteslit(b"CIVI");
        reveal_byteslit(b"CCV");
        reveal_byteslit(b"CIVINI");
        reveal_byteslit(b"CIIN");
        reveal_byteslit(b"CIIIN");
        reveal_byteslit(b"CIINIIN");
        reveal_byteslit(b"CII");
        reveal_byteslit(b"CIVVI");
        reveal_byteslit(b"CIII");
        reveal_byteslit(b"CIN");
        reveal_byteslit(b"V");
        reveal_byteslit(b"N");
        reveal_byteslit(b"R");
        assert(r@ =~= letters(i as int));
    }
    r
}

// The schema indicator of a functor, 22 = none.
pub fn indicator_of(name: &Vec<u8>, arity: usize) -> (i: usize)
    ensures
        i <= 22,
{
    let mut i = 0usize;
    while i < 22
        invariant
            i <= 22,
        decreases 22 - i,
    {
        if indicator_named(name, i) {
            return i;
        }
        i += 1;
    }
    22
}

// What a variable has been read as.
const NUMBER: u8 = 1;

const REFERENCE: u8 = 2;

fn read_as(marks: &mut Vec<u8>, key: usize, kind: u8) -> (ok: bool)
    ensures
        final(marks)@.len() == old(marks)@.len(),
{
    if key >= marks.len() {
        return false;
    }
    let m = marks[key];
    if m != 0 && m != kind {
        return false;
    }
    marks.set(key, kind);
    true
}

// The variables of an identity's Deps are references; in a body there are none.
fn deps_ok(arena: &ETermArena, root: usize, head: bool, marks: &mut Vec<u8>) -> (ok: bool)
    requires
        root_ok(arena, root),
    ensures
        final(marks)@.len() == old(marks)@.len(),
    decreases root,
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Nil => true,
        ENodeKind::Comp { child_roots, .. } => {
            if !head || child_roots.len() != 2 {
                return false;
            }
            let (first, rest) = (child_roots[0], child_roots[1]);
            let ok = match &arena.nodes[first].kind {
                ENodeKind::Var { key, .. } => read_as(marks, *key, REFERENCE),
                _ => false,
            };
            ok && deps_ok(arena, rest, head, marks)
        },
        _ => false,
    }
}

fn arg_ok(arena: &ETermArena, root: usize, sort: u8, head: bool, marks: &mut Vec<u8>) -> (ok: bool)
    requires
        root_ok(arena, root),
    ensures
        final(marks)@.len() == old(marks)@.len(),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
        reveal_strlit("$guideline_id");
        reveal_byteslit(b"$guideline_id");
        assert(b"$guideline_id"@ =~= ckc_spec::v1text::ascii("$guideline_id"@));
        reveal(ckc_spec::v1text::ascii);
    }
    if sort == 82 {
        // R: metadata's own law (G1) fixes a record's compounds.
        return match &arena.nodes[root].kind {
            ENodeKind::Var { .. } => false,
            _ => true,
        };
    }
    match &arena.nodes[root].kind {
        ENodeKind::Var { key, .. } => {
            if sort == 86 || sort == 83 {
                false
            } else {
                read_as(
                    marks,
                    *key,
                    if sort == 78 {
                        NUMBER
                    } else {
                        REFERENCE
                    },
                )
            }
        },
        ENodeKind::Atom { .. } => sort != 83,
        ENodeKind::Int { .. } => sort != 86,
        ENodeKind::Nil => false,
        ENodeKind::Comp { name, child_roots, .. } => {
            if sort == 86 || sort == 83 {
                return false;
            }
            if name_is(name, b"$guideline_id", Ghost("$guideline_id"@)) && child_roots.len() == 5 {
                sort != 78 && deps_ok(arena, child_roots[4], head, marks)
            } else {
                true
            }
        },
    }
}

fn literal_ok(arena: &ETermArena, root: usize, head: bool, marks: &mut Vec<u8>) -> (ok: bool)
    requires
        root_ok(arena, root),
    ensures
        final(marks)@.len() == old(marks)@.len(),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let test = crate::compare_impl::is_builtin_exec(name, child_roots.len());
            let i = indicator_of(name, child_roots.len());
            if !test && i == 22 {
                return false;
            }
            let sorts = sorts_of(i);
            let mut k = 0usize;
            while k < child_roots.len()
                invariant
                    arena_ok(arena),
                    k <= child_roots@.len(),
                    marks@.len() == old(marks)@.len(),
                    forall|q: int|
                        0 <= q < child_roots@.len() ==> #[trigger] child_roots@[q]
                            < arena.nodes@.len(),
                decreases child_roots@.len() - k,
            {
                let sort = if test {
                    78
                } else if k < sorts.len() {
                    sorts[k]
                } else {
                    82
                };
                if !arg_ok(arena, child_roots[k], sort, head, marks) {
                    return false;
                }
                k += 1;
            }
            true
        },
        _ => false,
    }
}

// The shape law on a knowledge clause whose variables are below n (contract wfc D6).
pub fn shape_ok(arena: &ETermArena, clause: &EClause, n: usize) -> (ok: bool)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
{
    let mut marks: Vec<u8> = Vec::with_capacity(n);
    while marks.len() < n
        invariant
            marks@.len() <= n,
        decreases n - marks@.len(),
    {
        marks.push(0);
    }
    if !literal_ok(arena, clause.head, true, &mut marks) {
        return false;
    }
    let mut j = 0usize;
    while j < clause.body.len()
        invariant
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            j <= clause.body@.len(),
        decreases clause.body@.len() - j,
    {
        assert(body_item_valid(arena.nodes@, &clause.body@[j as int]));
        match &clause.body[j] {
            EBodyItem::Pos { root } => {
                if !literal_ok(arena, *root, false, &mut marks) {
                    return false;
                }
            },
            EBodyItem::Naf { roots } => {
                let mut k = 0usize;
                while k < roots.len()
                    invariant
                        arena_ok(arena),
                        roots_valid(arena.nodes@, roots@),
                        k <= roots@.len(),
                    decreases roots@.len() - k,
                {
                    if !literal_ok(arena, roots[k], false, &mut marks) {
                        return false;
                    }
                    k += 1;
                }
            },
        }
        j += 1;
    }
    true
}

} // verus!
