#[cfg(verus_keep_ghost)]
use crate::k2_engine::{root_terms, roots_valid};
use crate::k2_manifest::udec_vec;
use crate::k2_reject::{
    empty_arena, one_child, push_named_atom, push_named_comp, push_usize_int, two_children,
};
use crate::k2_term::{ETermArena, push_int, term_line};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, root_ok};
use crate::k2_walk::list_root;
#[cfg(verus_keep_ghost)]
use crate::wf_join::{prefix_push, prefix_trans};
#[cfg(verus_keep_ghost)]
use crate::wf_pair::added;
use crate::wf_pair::{put_comp, put_var};
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::list_term;
use ckc_spec::replay::*;
use ckc_spec::term::Term;
use ckc_spec::wfm::*;
use vstd::prelude::*;
use vstd::slice::slice_to_vec;

verus! {

// The rendered rows (contract wfc D9): `ace_to_pl_error(<class>, <detail>)` built in a fresh
// arena, printed by the verified writer (`k2_term::term_line` = `replay::error_line`'s bytes).
struct ERooted {
    arena: ETermArena,
    root: usize,
}

// An atom whose name is a byte literal: the literal's bytes = `ascii(s)`.
fn push_literal_atom(arena: &mut ETermArena, bytes: &[u8], s: Ghost<Seq<char>>) -> (root: usize)
    requires
        arena_ok(old(arena)),
        bytes@ == ckc_spec::v1text::ascii(s@),
    ensures
        arena_ok(final(arena)),
        root == old(arena).nodes@.len(),
        final(arena).nodes@ == old(arena).nodes@.push(final(arena).nodes@[root as int]),
        final(arena)@[root as int] == atom(s@),
        root_ok(final(arena), root),
{
    let root = push_named_atom(arena, bytes, Ghost(ckc_spec::v1text::ascii(s@)));
    proof {
        reveal(atom);
        reveal(root_ok);
    }
    root
}

// f(child) for a literal functor f.
fn push_literal_comp1(
    arena: &mut ETermArena,
    bytes: &[u8],
    f: Ghost<Seq<char>>,
    child: usize,
    child_term: Ghost<Term>,
) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == child_term@,
        bytes@ == ckc_spec::v1text::ascii(f@),
    ensures
        arena_ok(final(arena)),
        root == old(arena).nodes@.len(),
        final(arena).nodes@ == old(arena).nodes@.push(final(arena).nodes@[root as int]),
        final(arena)@[root as int] == comp1(f@, child_term@),
        root_ok(final(arena), root),
{
    let roots = one_child(arena, child, child_term);
    proof {
        reveal(root_ok);
    }
    let ghost name = ckc_spec::v1text::ascii(f@);
    let ghost args = seq![child_term@];
    let root = push_named_comp(arena, bytes, Ghost(name), roots, Ghost(args));
    proof {
        reveal(comp1);
        reveal(root_ok);
    }
    root
}

// ace_to_pl_error(<class>, <detail>) over a detail already in the arena → its error line.
fn error_line_of(
    rooted: ERooted,
    class_bytes: &[u8],
    class: Ghost<Seq<char>>,
    detail: Ghost<Term>,
) -> (err: Vec<u8>)
    requires
        root_ok(&rooted.arena, rooted.root),
        rooted.arena@[rooted.root as int] == detail@,
        class_bytes@ == ckc_spec::v1text::ascii(class@),
    ensures
        err@ == error_line(class@, detail@),
{
    let mut arena = rooted.arena;
    let class_root = push_literal_atom(&mut arena, class_bytes, class);
    let outer_bytes: &[u8] = b"ace_to_pl_error";
    proof {
        reveal_strlit("ace_to_pl_error");
        reveal_byteslit(b"ace_to_pl_error");
        assert(b"ace_to_pl_error"@ =~= ckc_spec::v1text::ascii("ace_to_pl_error"@));
        reveal(ckc_spec::v1text::ascii);
        reveal(root_ok);
        assert(arena@[rooted.root as int] == detail@);
    }
    let children = two_children(&arena, class_root, rooted.root, Ghost(atom(class@)), detail);
    let ghost outer = ckc_spec::v1text::ascii("ace_to_pl_error"@);
    proof {
        assert(outer_bytes@ == outer);
    }
    let ghost args = seq![atom(class@), detail@];
    let root = push_named_comp(&mut arena, outer_bytes, Ghost(outer), children, Ghost(args));
    proof {
        reveal(root_ok);
    }
    let err = term_line(&arena, root);
    proof {
        reveal(error_line);
    }
    err
}

// resource(<kind>) (D9).
fn resource_root(arena: &mut ETermArena, k: &EResource) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == resource_term(k@),
{
    let ghost a0 = arena.nodes@;
    let kind = match k {
        EResource::Deadline => {
            proof {
                reveal_strlit("deadline");
                reveal_byteslit(b"deadline");
                assert(b"deadline"@ =~= ckc_spec::v1text::ascii("deadline"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"deadline", Ghost("deadline"@))
        },
        EResource::Memory => {
            proof {
                reveal_strlit("memory");
                reveal_byteslit(b"memory");
                assert(b"memory"@ =~= ckc_spec::v1text::ascii("memory"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"memory", Ghost("memory"@))
        },
        EResource::TermSize => {
            proof {
                reveal_strlit("term_size");
                reveal_byteslit(b"term_size");
                assert(b"term_size"@ =~= ckc_spec::v1text::ascii("term_size"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"term_size", Ghost("term_size"@))
        },
        EResource::NumberSize => {
            proof {
                reveal_strlit("number_size");
                reveal_byteslit(b"number_size");
                assert(b"number_size"@ =~= ckc_spec::v1text::ascii("number_size"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"number_size", Ghost("number_size"@))
        },
        EResource::Work => {
            proof {
                reveal_strlit("work");
                reveal_byteslit(b"work");
                assert(b"work"@ =~= ckc_spec::v1text::ascii("work"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"work", Ghost("work"@))
        },
    };
    let ghost a1 = arena.nodes@;
    let ghost kind_term = arena@[kind as int];
    proof {
        reveal_strlit("resource");
        reveal_byteslit(b"resource");
        assert(b"resource"@ =~= ckc_spec::v1text::ascii("resource"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(arena, b"resource", Ghost("resource"@), kind, Ghost(kind_term));
    proof {
        reveal(resource_term);
        reveal(comp1);
        reveal(atom);
        crate::k2_load::prefix_chain(a0, a1, arena.nodes@);
    }
    root
}

// An indeterminate row over a detail already in the arena.
fn indeterminate(rooted: ERooted, detail: Ghost<Term>) -> (o: EOut)
    requires
        root_ok(&rooted.arena, rooted.root),
        rooted.arena@[rooted.root as int] == detail@,
    ensures
        o@ == reject(3, "indeterminate"@, detail@),
{
    proof {
        reveal_strlit("indeterminate");
        reveal_byteslit(b"indeterminate");
        assert(b"indeterminate"@ =~= ckc_spec::v1text::ascii("indeterminate"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let err = error_line_of(rooted, b"indeterminate", Ghost("indeterminate"@), detail);
    let out: Vec<u8> = Vec::new();
    proof {
        assert(out@ =~= Seq::<u8>::empty());
    }
    EOut { rc: 3, out, err }
}

// A bound the kernel or its caller reached.
pub fn bound_row(k: &EResource) -> (o: EOut)
    ensures
        o@ == row_out(Row::Bound(k@)),
{
    let mut arena = empty_arena();
    let root = resource_root(&mut arena, k);
    indeterminate(ERooted { arena, root }, Ghost(resource_term(k@)))
}

// internal(unsettled): a fact the kernel could not settle = its own defect.
pub fn unsettled_row() -> (o: EOut)
    ensures
        o@ == row_out(Row::Unsettled),
{
    let mut arena = empty_arena();
    proof {
        reveal_strlit("unsettled");
        reveal_byteslit(b"unsettled");
        assert(b"unsettled"@ =~= ckc_spec::v1text::ascii("unsettled"@));
        reveal_strlit("internal");
        reveal_byteslit(b"internal");
        assert(b"internal"@ =~= ckc_spec::v1text::ascii("internal"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let leaf = push_literal_atom(&mut arena, b"unsettled", Ghost("unsettled"@));
    let root = push_literal_comp1(
        &mut arena,
        b"internal",
        Ghost("internal"@),
        leaf,
        Ghost(atom("unsettled"@)),
    );
    indeterminate(ERooted { arena, root }, Ghost(comp1("internal"@, atom("unsettled"@))))
}

// --- the producer's rows ---
// A signed integer leaf: spelling = `dec_bytes`, magnitude = `udec_bytes` of |v|.
fn push_i32_int(arena: &mut ETermArena, v: i32) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        root_ok(final(arena), root),
        final(arena)@[root as int] == Term::Int(v as int),
{
    let negative = v < 0;
    let wide = v as i64;
    let mag: usize = if negative {
        (-wide) as usize
    } else {
        wide as usize
    };
    let magnitude = udec_vec(mag);
    let mut spelling = Vec::new();
    if negative {
        spelling.push(0x2Du8);
    }
    let mut digits = udec_vec(mag);
    spelling.append(&mut digits);
    proof {
        reveal(ckc_spec::v1text::dec_bytes);
        if negative {
            assert(mag as int == -(v as int));
            assert(spelling@ =~= seq![0x2Du8] + ckc_spec::v1text::udec_bytes(mag as nat));
        } else {
            assert(mag as int == v as int);
            assert(spelling@ =~= ckc_spec::v1text::udec_bytes(mag as nat));
        }
    }
    let root = push_int(arena, spelling, magnitude, negative, Ghost(v as int));
    proof {
        reveal(root_ok);
    }
    root
}

// The argument of model_producer(<kind>).
spec fn kind_term(k: ProducerKind) -> Term {
    match k {
        ProducerKind::Missing => atom("missing"@),
        ProducerKind::Version => atom("version"@),
        ProducerKind::Exit(rc) => comp1("exit"@, Term::Int(rc)),
        ProducerKind::Signal(n) => comp1("signal"@, Term::Int(n as int)),
        ProducerKind::Protocol => atom("protocol"@),
        ProducerKind::Undefined => atom("undefined"@),
        ProducerKind::Reported(r) => resource_term(r),
    }
}

fn kind_root(arena: &mut ETermArena, k: &EProducerKind) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        root_ok(final(arena), root),
        final(arena)@[root as int] == kind_term(k@),
{
    match k {
        EProducerKind::Missing => {
            proof {
                reveal_strlit("missing");
                reveal_byteslit(b"missing");
                assert(b"missing"@ =~= ckc_spec::v1text::ascii("missing"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"missing", Ghost("missing"@))
        },
        EProducerKind::Version => {
            proof {
                reveal_strlit("version");
                reveal_byteslit(b"version");
                assert(b"version"@ =~= ckc_spec::v1text::ascii("version"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"version", Ghost("version"@))
        },
        EProducerKind::Protocol => {
            proof {
                reveal_strlit("protocol");
                reveal_byteslit(b"protocol");
                assert(b"protocol"@ =~= ckc_spec::v1text::ascii("protocol"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"protocol", Ghost("protocol"@))
        },
        EProducerKind::Undefined => {
            proof {
                reveal_strlit("undefined");
                reveal_byteslit(b"undefined");
                assert(b"undefined"@ =~= ckc_spec::v1text::ascii("undefined"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_atom(arena, b"undefined", Ghost("undefined"@))
        },
        EProducerKind::Exit(rc) => {
            let leaf = push_i32_int(arena, *rc);
            proof {
                reveal_strlit("exit");
                reveal_byteslit(b"exit");
                assert(b"exit"@ =~= ckc_spec::v1text::ascii("exit"@));
                reveal(ckc_spec::v1text::ascii);
            }
            push_literal_comp1(arena, b"exit", Ghost("exit"@), leaf, Ghost(Term::Int(*rc as int)))
        },
        EProducerKind::Signal(n) => {
            let leaf = push_usize_int(arena, *n as usize);
            proof {
                reveal_strlit("signal");
                reveal_byteslit(b"signal");
                assert(b"signal"@ =~= ckc_spec::v1text::ascii("signal"@));
                reveal(ckc_spec::v1text::ascii);
                reveal(root_ok);
            }
            push_literal_comp1(
                arena,
                b"signal",
                Ghost("signal"@),
                leaf,
                Ghost(Term::Int(*n as int)),
            )
        },
        EProducerKind::Memory => resource_root(arena, &EResource::Memory),
        EProducerKind::TermSize => resource_root(arena, &EResource::TermSize),
        EProducerKind::NumberSize => resource_root(arena, &EResource::NumberSize),
    }
}

// What the caller saw of a producer that gave no list.
pub fn producer_row(k: &EProducerKind) -> (o: EOut)
    ensures
        o@ == row_out(Row::Producer(k@)),
{
    let mut arena = empty_arena();
    let kind = kind_root(&mut arena, k);
    proof {
        reveal_strlit("model_producer");
        reveal_byteslit(b"model_producer");
        assert(b"model_producer"@ =~= ckc_spec::v1text::ascii("model_producer"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(
        &mut arena,
        b"model_producer",
        Ghost("model_producer"@),
        kind,
        Ghost(kind_term(k@)),
    );
    indeterminate(ERooted { arena, root }, Ghost(producer_term(k@)))
}

// `model-check`'s line for an accepted list.
pub fn meter_line_of(rows: usize, n: usize) -> (out: Vec<u8>)
    ensures
        out@ == meter_line(rows as nat, n as nat),
{
    let a: &[u8] = b"ace_to_pl model ok ";
    let b: &[u8] = b" documents ";
    let c: &[u8] = b" facts\n";
    proof {
        reveal_strlit("ace_to_pl model ok ");
        reveal_byteslit(b"ace_to_pl model ok ");
        reveal_strlit(" documents ");
        reveal_byteslit(b" documents ");
        reveal_strlit(" facts\n");
        reveal_byteslit(b" facts\n");
        assert(a@ =~= ckc_spec::v1text::ascii("ace_to_pl model ok "@));
        assert(b@ =~= ckc_spec::v1text::ascii(" documents "@));
        assert(c@ =~= ckc_spec::v1text::ascii(" facts\n"@));
        reveal(ckc_spec::check::nat_bytes);
    }
    let mut out = slice_to_vec(a);
    let mut rows_text = udec_vec(rows);
    out.append(&mut rows_text);
    let mut between = slice_to_vec(b);
    out.append(&mut between);
    let mut count = udec_vec(n);
    out.append(&mut count);
    let mut end = slice_to_vec(c);
    out.append(&mut end);
    out
}

// --- refusals ---
fn proof_row(rooted: ERooted, detail: Ghost<Term>) -> (o: EOut)
    requires
        root_ok(&rooted.arena, rooted.root),
        rooted.arena@[rooted.root as int] == detail@,
    ensures
        o@ == proof_fail(detail@),
{
    proof {
        reveal_strlit("proof");
        reveal_byteslit(b"proof");
        assert(b"proof"@ =~= ckc_spec::v1text::ascii("proof"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let err = error_line_of(rooted, b"proof", Ghost("proof"@), detail);
    let out: Vec<u8> = Vec::new();
    proof {
        assert(out@ =~= Seq::<u8>::empty());
    }
    EOut { rc: 1, out, err }
}

fn wrap_collision(arena: &mut ETermArena, child: usize, t: Ghost<Term>) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == t@,
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1("namespace_collision"@, t@),
{
    let ghost a0 = arena.nodes@;
    proof {
        reveal_strlit("namespace_collision");
        reveal_byteslit(b"namespace_collision");
        assert(b"namespace_collision"@ =~= ckc_spec::v1text::ascii("namespace_collision"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(
        arena,
        b"namespace_collision",
        Ghost("namespace_collision"@),
        child,
        t,
    );
    proof {
        crate::wf_join::prefix_push(a0, arena.nodes@[root as int]);
    }
    root
}

fn wrap_question(arena: &mut ETermArena, child: usize, t: Ghost<Term>) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == t@,
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1("question"@, t@),
{
    let ghost a0 = arena.nodes@;
    proof {
        reveal_strlit("question");
        reveal_byteslit(b"question");
        assert(b"question"@ =~= ckc_spec::v1text::ascii("question"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(arena, b"question", Ghost("question"@), child, t);
    proof {
        crate::wf_join::prefix_push(a0, arena.nodes@[root as int]);
    }
    root
}

fn wrap_goal(arena: &mut ETermArena, child: usize, t: Ghost<Term>) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == t@,
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1("goal"@, t@),
{
    let ghost a0 = arena.nodes@;
    proof {
        reveal_strlit("goal");
        reveal_byteslit(b"goal");
        assert(b"goal"@ =~= ckc_spec::v1text::ascii("goal"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(arena, b"goal", Ghost("goal"@), child, t);
    proof {
        crate::wf_join::prefix_push(a0, arena.nodes@[root as int]);
    }
    root
}

fn wrap_model(arena: &mut ETermArena, child: usize, t: Ghost<Term>) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == t@,
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1("model"@, t@),
{
    let ghost a0 = arena.nodes@;
    proof {
        reveal_strlit("model");
        reveal_byteslit(b"model");
        assert(b"model"@ =~= ckc_spec::v1text::ascii("model"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(arena, b"model", Ghost("model"@), child, t);
    proof {
        crate::wf_join::prefix_push(a0, arena.nodes@[root as int]);
    }
    root
}

fn wrap_answers(arena: &mut ETermArena, child: usize, t: Ghost<Term>) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == t@,
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1("answers"@, t@),
{
    let ghost a0 = arena.nodes@;
    proof {
        reveal_strlit("answers");
        reveal_byteslit(b"answers");
        assert(b"answers"@ =~= ckc_spec::v1text::ascii("answers"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(arena, b"answers", Ghost("answers"@), child, t);
    proof {
        crate::wf_join::prefix_push(a0, arena.nodes@[root as int]);
    }
    root
}

fn wrap_line(arena: &mut ETermArena, child: usize, t: Ghost<Term>) -> (root: usize)
    requires
        root_ok(old(arena), child),
        old(arena)@[child as int] == t@,
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1("line"@, t@),
{
    let ghost a0 = arena.nodes@;
    proof {
        reveal_strlit("line");
        reveal_byteslit(b"line");
        assert(b"line"@ =~= ckc_spec::v1text::ascii("line"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let root = push_literal_comp1(arena, b"line", Ghost("line"@), child, t);
    proof {
        crate::wf_join::prefix_push(a0, arena.nodes@[root as int]);
    }
    root
}

// clause(<docid>, <ordinal>).
fn clause_root(arena: &mut ETermArena, docid: &Vec<u8>, ordinal: usize) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == clause_term(
            ClauseRef { docid: docid@, ordinal: ordinal as nat },
        ),
{
    let ghost a0 = arena.nodes@;
    let name = crate::k2_term::push_atom(arena, crate::k4_bytes::copy(docid.as_slice()));
    let ghost a1 = arena.nodes@;
    let number = push_usize_int(arena, ordinal);
    let ghost a2 = arena.nodes@;
    proof {
        reveal(root_ok);
        assert(arena@[name as int] == Term::Atom(docid@));
        reveal_strlit("clause");
        reveal_byteslit(b"clause");
        assert(b"clause"@ =~= ckc_spec::v1text::ascii("clause"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let ghost name_term = Term::Atom(docid@);
    let ghost number_term = Term::Int(ordinal as int);
    let children = two_children(arena, name, number, Ghost(name_term), Ghost(number_term));
    let ghost fname = ckc_spec::v1text::ascii("clause"@);
    let ghost args = seq![name_term, number_term];
    let root = push_named_comp(arena, b"clause", Ghost(fname), children, Ghost(args));
    proof {
        reveal(root_ok);
        reveal(clause_term);
        crate::k2_load::prefix_chain(a0, a1, a2);
        crate::k2_load::prefix_chain(a0, a2, arena.nodes@);
    }
    root
}

// A clause outside admission: its shape | its left-to-right safety.
pub fn admission_row(shape: bool, docid: &Vec<u8>, ordinal: usize) -> (o: EOut)
    ensures
        o@ == row_out(
            Row::Refused(
                Refusal::Admission(shape, ClauseRef { docid: docid@, ordinal: ordinal as nat }),
            ),
        ),
{
    let mut arena = empty_arena();
    proof {
        reveal_strlit("shape");
        reveal_byteslit(b"shape");
        assert(b"shape"@ =~= ckc_spec::v1text::ascii("shape"@));
        reveal_strlit("safety");
        reveal_byteslit(b"safety");
        assert(b"safety"@ =~= ckc_spec::v1text::ascii("safety"@));
        reveal_strlit("admission");
        reveal_byteslit(b"admission");
        assert(b"admission"@ =~= ckc_spec::v1text::ascii("admission"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let ghost c = ClauseRef { docid: docid@, ordinal: ordinal as nat };
    let ghost kind_term = atom(
        if shape {
            "shape"@
        } else {
            "safety"@
        },
    );
    let kind = if shape {
        push_literal_atom(&mut arena, b"shape", Ghost("shape"@))
    } else {
        push_literal_atom(&mut arena, b"safety", Ghost("safety"@))
    };
    let clause = clause_root(&mut arena, docid, ordinal);
    proof {
        reveal(root_ok);
        assert(arena@[kind as int] == kind_term);
    }
    let children = two_children(&arena, kind, clause, Ghost(kind_term), Ghost(clause_term(c)));
    let ghost fname = ckc_spec::v1text::ascii("admission"@);
    let ghost args = seq![kind_term, clause_term(c)];
    let root = push_named_comp(&mut arena, b"admission", Ghost(fname), children, Ghost(args));
    proof {
        reveal(root_ok);
    }
    proof_row(ERooted { arena, root }, Ghost(refusal_term(Refusal::Admission(shape, c))))
}

// A patient clause outside the boundary of the knowledge base (G3).
pub fn collision_row(docid: &Vec<u8>, ordinal: usize) -> (o: EOut)
    ensures
        o@ == row_out(
            Row::Refused(
                Refusal::NamespaceCollision(ClauseRef { docid: docid@, ordinal: ordinal as nat }),
            ),
        ),
{
    let mut arena = empty_arena();
    let ghost c = ClauseRef { docid: docid@, ordinal: ordinal as nat };
    let clause = clause_root(&mut arena, docid, ordinal);
    let root = wrap_collision(&mut arena, clause, Ghost(clause_term(c)));
    proof_row(ERooted { arena, root }, Ghost(refusal_term(Refusal::NamespaceCollision(c))))
}

// The first question goal that is not safe, 1-based.
pub fn goal_row(n: usize) -> (o: EOut)
    ensures
        o@ == row_out(Row::Refused(Refusal::Goal(n as nat))),
{
    let mut arena = empty_arena();
    let number = push_usize_int(&mut arena, n);
    proof {
        reveal(root_ok);
    }
    let inner = wrap_goal(&mut arena, number, Ghost(Term::Int(n as int)));
    let root = wrap_question(&mut arena, inner, Ghost(comp1("goal"@, Term::Int(n as int))));
    proof_row(ERooted { arena, root }, Ghost(refusal_term(Refusal::Goal(n as nat))))
}

// The first line that differs, 1-based: of a model | of an answers file.
pub fn line_row(model: bool, n: usize) -> (o: EOut)
    ensures
        o@ == row_out(
            Row::Refused(
                if model {
                    Refusal::ModelLine(n as nat)
                } else {
                    Refusal::AnswersLine(n as nat)
                },
            ),
        ),
{
    let mut arena = empty_arena();
    let number = push_usize_int(&mut arena, n);
    proof {
        reveal(root_ok);
    }
    let line = wrap_line(&mut arena, number, Ghost(Term::Int(n as int)));
    if model {
        let root = wrap_model(&mut arena, line, Ghost(line_term(n as nat)));
        proof_row(ERooted { arena, root }, Ghost(refusal_term(Refusal::ModelLine(n as nat))))
    } else {
        let root = wrap_answers(&mut arena, line, Ghost(line_term(n as nat)));
        proof_row(ERooted { arena, root }, Ghost(refusal_term(Refusal::AnswersLine(n as nat))))
    }
}

// --- a cycle of the static gate ---
pub enum EPosition {
    Item(usize),
    Naf(usize, usize),
}

impl View for EPosition {
    type V = Position;

    open spec fn view(&self) -> Position {
        match self {
            EPosition::Item(i) => Position::Item(*i as nat),
            EPosition::Naf(i, j) => Position::Naf(*i as nat, *j as nat),
        }
    }
}

pub open spec fn edge_shown(t: Term) -> bool {
    exists|e: Edge| #[trigger] edge_term(e) == t
}

pub open spec fn step_shown(t: Term) -> bool {
    exists|s: Step| #[trigger] step_term(s) == t
}

pub open spec fn entry_shown(negative: bool, t: Term) -> bool {
    if negative {
        edge_shown(t)
    } else {
        step_shown(t)
    }
}

// The arena grew by an entry of a cycle.
pub open spec fn entered(
    a: Seq<crate::k2_term::ENode>,
    b: &ETermArena,
    r: usize,
    negative: bool,
) -> bool {
    &&& arena_ok(b)
    &&& a.is_prefix_of(b.nodes@)
    &&& r < b.nodes@.len()
    &&& entry_shown(negative, b.nodes@[r as int].term@)
}

// name(<args>), its name a byte literal.
fn put_named(
    arena: &mut ETermArena,
    name: &[u8],
    kids: Vec<usize>,
    Ghost(f): Ghost<Seq<char>>,
    Ghost(args): Ghost<Seq<Term>>,
) -> (root: usize)
    requires
        arena_ok(old(arena)),
        name@ == ckc_spec::v1text::ascii(f),
        kids@.len() > 0,
        roots_valid(old(arena).nodes@, kids@),
        root_terms(old(arena).nodes@, kids@) == args,
    ensures
        added(old(arena).nodes@, final(arena), root, Term::Comp(ckc_spec::v1text::ascii(f), args)),
{
    put_comp(arena, slice_to_vec(name), kids)
}

fn put_int(arena: &mut ETermArena, n: usize) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        added(old(arena).nodes@, final(arena), root, Term::Int(n as int)),
{
    let ghost a = arena.nodes@;
    let r = push_usize_int(arena, n);
    proof {
        prefix_push(a, arena.nodes@[r as int]);
        assert(arena@[r as int] == arena.nodes@[r as int].term@);
    }
    r
}

fn put_clause(arena: &mut ETermArena, docid: &Vec<u8>, ordinal: usize) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        added(
            old(arena).nodes@,
            final(arena),
            root,
            clause_term(ClauseRef { docid: docid@, ordinal: ordinal as nat }),
        ),
{
    let r = clause_root(arena, docid, ordinal);
    assert(arena@[r as int] == arena.nodes@[r as int].term@);
    r
}

fn put_position(arena: &mut ETermArena, at: &EPosition) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        added(old(arena).nodes@, final(arena), root, position_term(at@)),
{
    proof {
        reveal_strlit("item");
        reveal_byteslit(b"item");
        assert(b"item"@ =~= ckc_spec::v1text::ascii("item"@));
        reveal_strlit("naf");
        reveal_byteslit(b"naf");
        assert(b"naf"@ =~= ckc_spec::v1text::ascii("naf"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let ghost a = arena.nodes@;
    let mut kids: Vec<usize> = Vec::new();
    match at {
        EPosition::Item(i) => {
            let x = put_int(arena, *i);
            kids.push(x);
            let ghost b = arena.nodes@;
            let ghost args = seq![Term::Int(*i as int)];
            assert(root_terms(b, kids@) =~= args);
            let r = put_named(arena, b"item", kids, Ghost("item"@), Ghost(args));
            proof {
                prefix_trans(a, b, arena.nodes@);
            }
            r
        },
        EPosition::Naf(i, j) => {
            let x = put_int(arena, *i);
            let ghost m = arena.nodes@;
            let y = put_int(arena, *j);
            kids.push(x);
            kids.push(y);
            let ghost b = arena.nodes@;
            let ghost args = seq![Term::Int(*i as int), Term::Int(*j as int)];
            assert(b[x as int] == m[x as int]);
            assert(root_terms(b, kids@) =~= args);
            let r = put_named(arena, b"naf", kids, Ghost("naf"@), Ghost(args));
            proof {
                prefix_trans(a, m, b);
                prefix_trans(a, b, arena.nodes@);
            }
            r
        },
    }
}

// One edge of a negative cycle: the consumer reads the producer at the position.
pub fn put_edge(
    arena: &mut ETermArena,
    docid: &Vec<u8>,
    ordinal: usize,
    at: &EPosition,
    from: &Vec<u8>,
    producer: usize,
) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        entered(old(arena).nodes@, final(arena), root, true),
{
    proof {
        reveal_strlit("edge");
        reveal_byteslit(b"edge");
        assert(b"edge"@ =~= ckc_spec::v1text::ascii("edge"@));
        reveal_strlit("neg");
        reveal_byteslit(b"neg");
        assert(b"neg"@ =~= ckc_spec::v1text::ascii("neg"@));
        reveal_strlit("pos");
        reveal_byteslit(b"pos");
        assert(b"pos"@ =~= ckc_spec::v1text::ascii("pos"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let negative = match at {
        EPosition::Naf(_, _) => true,
        EPosition::Item(_) => false,
    };
    let ghost e = Edge {
        consumer: ClauseRef { docid: docid@, ordinal: ordinal as nat },
        position: at@,
        producer: ClauseRef { docid: from@, ordinal: producer as nat },
        negative,
    };
    let ghost a = arena.nodes@;
    let w = put_clause(arena, docid, ordinal);
    let ghost b = arena.nodes@;
    let x = put_position(arena, at);
    let ghost c = arena.nodes@;
    let y = put_clause(arena, from, producer);
    let ghost d = arena.nodes@;
    let z = if negative {
        push_literal_atom(arena, b"neg", Ghost("neg"@))
    } else {
        push_literal_atom(arena, b"pos", Ghost("pos"@))
    };
    let ghost f = arena.nodes@;
    let mut kids: Vec<usize> = Vec::new();
    kids.push(w);
    kids.push(x);
    kids.push(y);
    kids.push(z);
    let ghost args = seq![
        clause_term(e.consumer),
        position_term(e.position),
        clause_term(e.producer),
        atom(
            if e.negative {
                "neg"@
            } else {
                "pos"@
            },
        ),
    ];
    proof {
        prefix_push(d, f[z as int]);
        assert(arena@[z as int] == f[z as int].term@);
        assert(f[w as int] == b[w as int]);
        assert(f[x as int] == c[x as int]);
        assert(f[y as int] == d[y as int]);
        assert(root_terms(f, kids@) =~= args);
    }
    let r = put_named(arena, b"edge", kids, Ghost("edge"@), Ghost(args));
    proof {
        prefix_trans(a, b, c);
        prefix_trans(a, c, d);
        prefix_trans(a, d, f);
        prefix_trans(a, f, arena.nodes@);
        assert(edge_term(e) == Term::Comp(ckc_spec::v1text::ascii("edge"@), args));
    }
    r
}

// One step of a growth cycle: the clause carries what it reads at the item in these variables.
pub fn put_step(
    arena: &mut ETermArena,
    docid: &Vec<u8>,
    ordinal: usize,
    item: usize,
    sources: &Vec<usize>,
) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        entered(old(arena).nodes@, final(arena), root, false),
{
    proof {
        reveal_strlit("step");
        reveal_byteslit(b"step");
        assert(b"step"@ =~= ckc_spec::v1text::ascii("step"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let at = EPosition::Item(item);
    let ghost s = Step {
        clause: ClauseRef { docid: docid@, ordinal: ordinal as nat },
        position: at@,
        sources: sources@.map_values(|x: usize| x as nat),
    };
    let ghost a = arena.nodes@;
    let x = put_clause(arena, docid, ordinal);
    let ghost b = arena.nodes@;
    let y = put_position(arena, &at);
    let ghost c = arena.nodes@;
    let mut vars: Vec<usize> = Vec::new();
    let mut k = 0usize;
    proof {
        crate::wf_join::prefix_refl(c);
    }
    while k < sources.len()
        invariant
            arena_ok(arena),
            c.is_prefix_of(arena.nodes@),
            k <= sources@.len(),
            vars@.len() == k,
            roots_valid(arena.nodes@, vars@),
            forall|q: int|
                0 <= q < k ==> arena.nodes@[#[trigger] vars@[q] as int].term@ == Term::Var(
                    sources@[q] as nat,
                ),
        decreases sources@.len() - k,
    {
        let ghost m = arena.nodes@;
        let ghost v0 = vars@;
        let v = put_var(arena, sources[k]);
        proof {
            prefix_trans(c, m, arena.nodes@);
            assert forall|q: int| 0 <= q < k implies arena.nodes@[#[trigger] v0[q] as int].term@
                == Term::Var(sources@[q] as nat) by {
                assert(arena.nodes@[v0[q] as int] == m[v0[q] as int]);
            }
        }
        vars.push(v);
        k += 1;
    }
    let ghost d = arena.nodes@;
    let z = list_root(arena, &vars);
    let ghost f = arena.nodes@;
    let mut kids: Vec<usize> = Vec::new();
    kids.push(x);
    kids.push(y);
    kids.push(z);
    let ghost args = seq![
        clause_term(s.clause),
        position_term(s.position),
        list_term(s.sources.map_values(|x: nat| Term::Var(x))),
    ];
    proof {
        assert(root_terms(d, vars@) =~= s.sources.map_values(|x: nat| Term::Var(x)));
        assert(arena@[z as int] == f[z as int].term@);
        prefix_trans(b, c, d);
        prefix_trans(b, d, f);
        prefix_trans(c, d, f);
        assert(f[x as int] == b[x as int]);
        assert(f[y as int] == c[y as int]);
        assert(root_terms(f, kids@) =~= args);
    }
    let r = put_named(arena, b"step", kids, Ghost("step"@), Ghost(args));
    proof {
        prefix_trans(a, b, f);
        prefix_trans(a, f, arena.nodes@);
        assert(step_term(s) == Term::Comp(ckc_spec::v1text::ascii("step"@), args));
    }
    r
}

pub open spec fn cycle_of(negative: bool, ts: Seq<Term>) -> Refusal {
    if negative {
        Refusal::NegativeCycle(
            ts.map_values(|t: Term| choose|e: Edge| #[trigger] edge_term(e) == t),
        )
    } else {
        Refusal::GrowthCycle(ts.map_values(|t: Term| choose|s: Step| #[trigger] step_term(s) == t))
    }
}

proof fn cycle_shown(negative: bool, ts: Seq<Term>)
    requires
        forall|k: int| 0 <= k < ts.len() ==> entry_shown(negative, #[trigger] ts[k]),
    ensures
        refusal_term(cycle_of(negative, ts)) == comp1(
            if negative {
                "negative_cycle"@
            } else {
                "growth_cycle"@
            },
            list_term(ts),
        ),
{
    if negative {
        let es = ts.map_values(|t: Term| choose|e: Edge| #[trigger] edge_term(e) == t);
        assert(es.map_values(|e: Edge| edge_term(e)) =~= ts) by {
            assert forall|k: int| 0 <= k < ts.len() implies edge_term(#[trigger] es[k])
                == ts[k] by {
                assert(entry_shown(negative, ts[k]));
            }
        }
    } else {
        let ss = ts.map_values(|t: Term| choose|s: Step| #[trigger] step_term(s) == t);
        assert(ss.map_values(|s: Step| step_term(s)) =~= ts) by {
            assert forall|k: int| 0 <= k < ts.len() implies step_term(#[trigger] ss[k])
                == ts[k] by {
                assert(entry_shown(negative, ts[k]));
            }
        }
    }
}

// A refused cycle, its entries built in the arena.
pub fn cycle_row(arena: ETermArena, negative: bool, entries: &Vec<usize>) -> (o: EOut)
    requires
        arena_ok(&arena),
        roots_valid(arena.nodes@, entries@),
        forall|k: int|
            0 <= k < entries@.len() ==> entry_shown(
                negative,
                arena.nodes@[#[trigger] entries@[k] as int].term@,
            ),
    ensures
        o@ == row_out(Row::Refused(cycle_of(negative, root_terms(arena.nodes@, entries@)))),
{
    let ghost ts = root_terms(arena.nodes@, entries@);
    let mut arena = arena;
    proof {
        reveal_strlit("negative_cycle");
        reveal_byteslit(b"negative_cycle");
        assert(b"negative_cycle"@ =~= ckc_spec::v1text::ascii("negative_cycle"@));
        reveal_strlit("growth_cycle");
        reveal_byteslit(b"growth_cycle");
        assert(b"growth_cycle"@ =~= ckc_spec::v1text::ascii("growth_cycle"@));
        reveal(ckc_spec::v1text::ascii);
        assert forall|k: int| 0 <= k < ts.len() implies entry_shown(negative, #[trigger] ts[k]) by {
            assert(entries@[k] < arena.nodes@.len());
        }
        cycle_shown(negative, ts);
    }
    let list = list_root(&mut arena, entries);
    let root = if negative {
        push_literal_comp1(
            &mut arena,
            b"negative_cycle",
            Ghost("negative_cycle"@),
            list,
            Ghost(list_term(ts)),
        )
    } else {
        push_literal_comp1(
            &mut arena,
            b"growth_cycle",
            Ghost("growth_cycle"@),
            list,
            Ghost(list_term(ts)),
        )
    };
    proof_row(ERooted { arena, root }, Ghost(refusal_term(cycle_of(negative, ts))))
}

} // verus!
