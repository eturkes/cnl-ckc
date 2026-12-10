use crate::k2_manifest::udec_vec;
use crate::k2_reject::{
    empty_arena, one_child, push_named_atom, push_named_comp, push_usize_int, two_children,
};
use crate::k2_term::{ETermArena, push_int, term_line};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, root_ok};
use ckc_spec::model::*;
use ckc_spec::mp::*;
use ckc_spec::replay::*;
use ckc_spec::ta::*;
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

// The rendered rows: `ace_to_pl_error(<class>, <detail>)` built in a fresh arena, printed by the
// verified writer (`k2_term::term_line` = `v1text::term_line` = `replay::error_line`'s bytes).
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

// resource(<kind>) (ta D1(a)).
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

// <kind> of model_producer(<kind>) (D2).
fn producer_kind_root(arena: &mut ETermArena, k: &EProducerKind) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        root_ok(final(arena), root),
        final(arena)@[root as int] == producer_kind_term(k@),
{
    proof {
        reveal(producer_kind_term);
        reveal(ckc_spec::v1text::ascii);
        reveal(atom);
        reveal(comp1);
    }
    match k {
        EProducerKind::Missing => {
            proof {
                reveal_strlit("missing");
                reveal_byteslit(b"missing");
                assert(b"missing"@ =~= ckc_spec::v1text::ascii("missing"@));
            }
            push_literal_atom(arena, b"missing", Ghost("missing"@))
        },
        EProducerKind::Version => {
            proof {
                reveal_strlit("version");
                reveal_byteslit(b"version");
                assert(b"version"@ =~= ckc_spec::v1text::ascii("version"@));
            }
            push_literal_atom(arena, b"version", Ghost("version"@))
        },
        EProducerKind::Protocol => {
            proof {
                reveal_strlit("protocol");
                reveal_byteslit(b"protocol");
                assert(b"protocol"@ =~= ckc_spec::v1text::ascii("protocol"@));
            }
            push_literal_atom(arena, b"protocol", Ghost("protocol"@))
        },
        EProducerKind::Undefined => {
            proof {
                reveal_strlit("undefined");
                reveal_byteslit(b"undefined");
                assert(b"undefined"@ =~= ckc_spec::v1text::ascii("undefined"@));
            }
            push_literal_atom(arena, b"undefined", Ghost("undefined"@))
        },
        EProducerKind::Exit(rc) => {
            let leaf = push_i32_int(arena, *rc);
            proof {
                reveal_strlit("exit");
                reveal_byteslit(b"exit");
                assert(b"exit"@ =~= ckc_spec::v1text::ascii("exit"@));
            }
            push_literal_comp1(arena, b"exit", Ghost("exit"@), leaf, Ghost(Term::Int(*rc as int)))
        },
        EProducerKind::Signal(n) => {
            let leaf = push_usize_int(arena, *n as usize);
            proof {
                reveal_strlit("signal");
                reveal_byteslit(b"signal");
                assert(b"signal"@ =~= ckc_spec::v1text::ascii("signal"@));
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
        EProducerKind::Reported(r) => resource_root(arena, r),
    }
}

// clause(<docid>, <ordinal>) (ta D1(a) clause_term).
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
    let name = push_atom_bytes(arena, docid);
    let ghost a1 = arena.nodes@;
    let number = push_usize_int(arena, ordinal);
    let ghost a2 = arena.nodes@;
    proof {
        reveal(root_ok);
        assert(arena@[name as int] == Term::Atom(docid@));
    }
    let ghost name_term = Term::Atom(docid@);
    let ghost number_term = Term::Int(ordinal as int);
    let children = two_children(arena, name, number, Ghost(name_term), Ghost(number_term));
    let lit: &[u8] = b"clause";
    proof {
        reveal_strlit("clause");
        reveal_byteslit(b"clause");
        assert(lit@ =~= ckc_spec::v1text::ascii("clause"@));
    }
    let ghost fname = ckc_spec::v1text::ascii("clause"@);
    let ghost args = seq![name_term, number_term];
    let root = push_named_comp(arena, lit, Ghost(fname), children, Ghost(args));
    proof {
        reveal(root_ok);
        reveal(clause_term);
        crate::k2_load::prefix_chain(a0, a1, a2);
        crate::k2_load::prefix_chain(a0, a2, arena.nodes@);
    }
    root
}

fn push_atom_bytes(arena: &mut ETermArena, name: &Vec<u8>) -> (root: usize)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        final(arena).nodes@ == old(arena).nodes@.push(final(arena).nodes@[root as int]),
        root == old(arena).nodes@.len(),
        final(arena)@[root as int] == Term::Atom(name@),
{
    crate::k2_term::push_atom(arena, name.clone())
}

// f(a, b) for a literal functor f over two roots.
fn push_literal_comp2(
    arena: &mut ETermArena,
    bytes: &[u8],
    f: Ghost<Seq<char>>,
    left: usize,
    right: usize,
    left_term: Ghost<Term>,
    right_term: Ghost<Term>,
) -> (root: usize)
    requires
        root_ok(old(arena), left),
        root_ok(old(arena), right),
        old(arena)@[left as int] == left_term@,
        old(arena)@[right as int] == right_term@,
        bytes@ == ckc_spec::v1text::ascii(f@),
    ensures
        arena_ok(final(arena)),
        final(arena).nodes@ == old(arena).nodes@.push(final(arena).nodes@[root as int]),
        root_ok(final(arena), root),
        final(arena)@[root as int] == Term::Comp(
            ckc_spec::v1text::ascii(f@),
            seq![left_term@, right_term@],
        ),
{
    let children = two_children(arena, left, right, left_term, right_term);
    let ghost name = ckc_spec::v1text::ascii(f@);
    let ghost args = seq![left_term@, right_term@];
    let root = push_named_comp(arena, bytes, Ghost(name), children, Ghost(args));
    proof {
        reveal(root_ok);
    }
    root
}

// error_line over a detail root already in a working arena.
fn error_line_at(
    arena: &mut ETermArena,
    root: usize,
    class_bytes: &[u8],
    class: Ghost<Seq<char>>,
    detail: Ghost<Term>,
) -> (err: Vec<u8>)
    requires
        root_ok(old(arena), root),
        old(arena)@[root as int] == detail@,
        class_bytes@ == ckc_spec::v1text::ascii(class@),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        err@ == error_line(class@, detail@),
{
    let ghost a0 = arena.nodes@;
    let class_root = push_literal_atom(arena, class_bytes, class);
    let ghost a1 = arena.nodes@;
    let outer_bytes: &[u8] = b"ace_to_pl_error";
    proof {
        reveal_strlit("ace_to_pl_error");
        reveal_byteslit(b"ace_to_pl_error");
        assert(outer_bytes@ =~= ckc_spec::v1text::ascii("ace_to_pl_error"@));
        reveal(root_ok);
        assert(arena@[root as int] == detail@);
    }
    let top = push_literal_comp2(
        arena,
        outer_bytes,
        Ghost("ace_to_pl_error"@),
        class_root,
        root,
        Ghost(atom(class@)),
        detail,
    );
    let err = term_line(arena, top);
    proof {
        reveal(error_line);
        crate::k2_load::prefix_chain(a0, a1, arena.nodes@);
    }
    err
}

// rc 1, stderr line 1 = error_line("proof", detail).
fn proof_out(arena: &mut ETermArena, root: usize, detail: Ghost<Term>) -> (o: EOut)
    requires
        root_ok(old(arena), root),
        old(arena)@[root as int] == detail@,
    ensures
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        o@ == proof_fail(detail@),
{
    let lit: &[u8] = b"proof";
    proof {
        reveal_strlit("proof");
        reveal_byteslit(b"proof");
        assert(lit@ =~= ckc_spec::v1text::ascii("proof"@));
    }
    let err = error_line_at(arena, root, lit, Ghost("proof"@), detail);
    proof {
        reveal(proof_fail);
        reveal(reject);
    }
    EOut { rc: 1, out: Vec::new(), err }
}

// Every model fact's root, valid + ground in the checked arena.
proof fn facts_ground(arena: &ETermArena, d: &crate::mc_check::EMcDecoded)
    requires
        arena_ok(arena),
        crate::mc_check::decoded_ok(arena.nodes@, d),
    ensures
        crate::k2_sort::roots_ok(arena, d.m.facts@),
        crate::k2_sort::roots_ground(arena, d.m.facts@),
        crate::k2_sort::root_terms(arena, d.m.facts@) == d.m.ms@,
{
    assert(crate::mc_model::model_ok(arena.nodes@, &d.m));
    assert forall|i: int| 0 <= i < d.m.facts@.len() implies d.m.facts@[i] < arena.nodes@.len()
        && arena@[d.m.facts@[i] as int] == d.m.ms@[i] by {
        assert(arena.nodes@[d.m.facts@[i] as int].term@ == d.m.ms@[i]);
    }
    assert(crate::k2_sort::root_terms(arena, d.m.facts@) =~= d.m.ms@);
}

// M's listing (D3): the model fact roots sorted unique in the standard order.
fn listing(arena: &ETermArena, d: &crate::mc_check::EMcDecoded) -> (sorted: Vec<usize>)
    requires
        arena_ok(arena),
        crate::mc_check::decoded_ok(arena.nodes@, d),
    ensures
        crate::k2_sort::roots_ok(arena, sorted@),
        canonical_model(crate::k2_sort::root_terms(arena, sorted@), d.m.ms@.to_iset()),
{
    proof {
        facts_ground(arena, d);
    }
    let sorted = crate::k2_sort::sort_unique(arena, &d.m.facts);
    proof {
        let ms = d.m.ms@;
        let rr = crate::k2_sort::root_terms(arena, sorted@);
        assert(rr == ckc_spec::engine::sort_unique(ms));
        crate::mc_order::sort_unique_canonical(ms);
        assert forall|t: Term| #[trigger] rr.to_iset().contains(t) == ms.to_iset().contains(t) by {
            crate::mc_model::iset_of_seq(rr, t);
            crate::mc_model::iset_of_seq(ms, t);
        }
        assert(rr.to_iset() =~= ms.to_iset());
    }
    sorted
}

// D3's lines: term_line per listed fact.
fn lines_out(arena: &ETermArena, sorted: &Vec<usize>) -> (out: Vec<u8>)
    requires
        crate::k2_sort::roots_ok(arena, sorted@),
    ensures
        out@ == lines_bytes(crate::k2_sort::root_terms(arena, sorted@)),
{
    let ghost rr = crate::k2_sort::root_terms(arena, sorted@);
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    proof {
        assert(rr.skip(0) =~= rr);
    }
    while i < sorted.len()
        invariant
            crate::k2_sort::roots_ok(arena, sorted@),
            rr == crate::k2_sort::root_terms(arena, sorted@),
            i <= sorted@.len(),
            out@ + lines_bytes(rr.skip(i as int)) == lines_bytes(rr),
        decreases sorted.len() - i,
    {
        proof {
            reveal(root_ok);
            assert(rr.skip(i as int).drop_first() =~= rr.skip(i as int + 1));
            assert(rr.skip(i as int)[0] == arena@[sorted@[i as int] as int]);
            reveal_with_fuel(lines_bytes, 2);
        }
        let mut line = term_line(arena, sorted[i]);
        let ghost before = out@;
        out.append(&mut line);
        proof {
            assert(lines_bytes(rr.skip(i as int)) == ckc_spec::v1text::term_line(
                rr.skip(i as int)[0],
            ) + lines_bytes(rr.skip(i as int).drop_first()));
            assert(out@ == before + ckc_spec::v1text::term_line(rr.skip(i as int)[0]));
            assert(out@ + lines_bytes(rr.skip(i as int + 1)) =~= before + lines_bytes(
                rr.skip(i as int),
            ));
        }
        i += 1;
    }
    proof {
        assert(rr.skip(sorted@.len() as int) =~= Seq::<Term>::empty());
        reveal_with_fuel(lines_bytes, 1);
        assert(out@ + Seq::<u8>::empty() =~= out@);
    }
    out
}

// `ace_to_pl model ok <n> documents <m> facts` + LF.
fn meter_out(n: usize, m: usize) -> (out: Vec<u8>)
    ensures
        out@ == meter_line(n as nat, m as nat),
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
    }
    let mut out = vstd::slice::slice_to_vec(a);
    let mut nb = udec_vec(n);
    out.append(&mut nb);
    let mut bb = vstd::slice::slice_to_vec(b);
    out.append(&mut bb);
    let mut mb = udec_vec(m);
    out.append(&mut mb);
    let mut cb = vstd::slice::slice_to_vec(c);
    out.append(&mut cb);
    proof {
        reveal(ckc_spec::check::nat_bytes);
        reveal(meter_line);
    }
    out
}

// A root kept across pushes: its index stays valid + its term unchanged.
proof fn kept(before: Seq<crate::k2_term::ENode>, after: &ETermArena, root: usize)
    requires
        before.is_prefix_of(after.nodes@),
        root < before.len(),
        arena_ok(after),
    ensures
        root_ok(after, root),
        after@[root as int] == before[root as int].term@,
{
    reveal(root_ok);
    assert(after.nodes@[root as int] == before[root as int]);
}

fn docid_of(d: &crate::mc_check::EMcDecoded, doc: usize) -> (out: Vec<u8>) {
    if doc < d.prog.docids.len() {
        d.prog.docids[doc].clone()
    } else {
        Vec::new()
    }
}

fn plus_one(k: usize) -> (out: usize) {
    if k < usize::MAX {
        k + 1
    } else {
        k
    }
}

// question(goal(<n>)) | question(row(<n>)) | identity(composition) | coverage(…) | claim(<k>):
// a comp1 chain over one leaf → its D2 line.
fn mc_out(arena: &mut ETermArena, root: usize, r: Ghost<McRefusal>) -> (o: EOut)
    requires
        root_ok(old(arena), root),
        old(arena)@[root as int] == mc_refusal_term(r@),
    ensures
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        o@ == mp_out(MpOutcome::RefusedMc(r@)),
        o.rc != 0,
{
    let o = proof_out(arena, root, Ghost(mc_refusal_term(r@)));
    proof {
        reveal(mp_out);
    }
    o
}

fn ta_out(arena: &mut ETermArena, root: usize, r: Ghost<Refusal>) -> (o: EOut)
    requires
        root_ok(old(arena), root),
        old(arena)@[root as int] == refusal_term(r@),
    ensures
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        o@ == mp_out(MpOutcome::Refused(r@)),
        o.rc != 0,
{
    let o = proof_out(arena, root, Ghost(refusal_term(r@)));
    proof {
        reveal(mp_out);
        reveal(refused);
    }
    o
}

// <n> wrapped twice: outer(inner(<n>)).
fn int_in(arena: &mut ETermArena, n: usize, inner: &[u8], inner_s: Ghost<Seq<char>>) -> (root:
    usize)
    requires
        arena_ok(old(arena)),
        inner@ == ckc_spec::v1text::ascii(inner_s@),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        root_ok(final(arena), root),
        final(arena)@[root as int] == comp1(inner_s@, Term::Int(n as int)),
{
    let ghost a0 = arena.nodes@;
    let leaf = push_usize_int(arena, n);
    let ghost a1 = arena.nodes@;
    proof {
        reveal(root_ok);
    }
    let root = push_literal_comp1(arena, inner, inner_s, leaf, Ghost(Term::Int(n as int)));
    proof {
        crate::k2_load::prefix_chain(a0, a1, arena.nodes@);
    }
    root
}

// D2's rendering of a failing stage (mc D9 + ta D1(a) + R6) over the checked arena.
pub fn render_fail(
    arena: &mut ETermArena,
    d: &crate::mc_check::EMcDecoded,
    f: crate::mc_check::EMcFail,
) -> (o: EOut)
    requires
        arena_ok(old(arena)),
        crate::mc_check::decoded_ok(old(arena).nodes@, d),
        f matches crate::mc_check::EMcFail::Unclaimed(i) ==> i < d.m.facts@.len(),
        f matches crate::mc_check::EMcFail::Closure { head, .. } ==> root_ok(old(arena), head),
    ensures
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        d2_row(o@),
        o.rc != 0,
{
    let ghost n0 = arena.nodes@;
    proof {
        reveal(ckc_spec::v1text::ascii);
        reveal(comp1);
        reveal(atom);
        reveal(mc_refusal_term);
        reveal(refusal_term);
    }
    match f {
        crate::mc_check::EMcFail::Admission { doc, ordinal, kind } => {
            let docid = docid_of(d, doc);
            let c = clause_root(arena, &docid, ordinal);
            let ghost n1 = arena.nodes@;
            let ghost cref = ClauseRef { docid: docid@, ordinal: ordinal as nat };
            match kind {
                crate::mc_admit::EAdmitKind::Shape => {
                    proof {
                        reveal_strlit("shape");
                        reveal_byteslit(b"shape");
                        assert(b"shape"@ =~= ckc_spec::v1text::ascii("shape"@));
                        reveal_strlit("admission");
                        reveal_byteslit(b"admission");
                        assert(b"admission"@ =~= ckc_spec::v1text::ascii("admission"@));
                    }
                    let k = push_literal_atom(arena, b"shape", Ghost("shape"@));
                    let ghost n2 = arena.nodes@;
                    proof {
                        reveal(root_ok);
                    }
                    let root = push_literal_comp2(
                        arena,
                        b"admission",
                        Ghost("admission"@),
                        k,
                        c,
                        Ghost(atom("shape"@)),
                        Ghost(clause_term(cref)),
                    );
                    let ghost n3 = arena.nodes@;
                    let ghost r = Refusal::Admission(true, cref);
                    let o = ta_out(arena, root, Ghost(r));
                    proof {
                        assert(mp_out(MpOutcome::Refused(r)) == o@);
                        crate::k2_load::prefix_chain(n0, n1, n2);
                        crate::k2_load::prefix_chain(n0, n2, n3);
                        crate::k2_load::prefix_chain(n0, n3, arena.nodes@);
                    }
                    o
                },
                crate::mc_admit::EAdmitKind::Safety => {
                    proof {
                        reveal_strlit("safety");
                        reveal_byteslit(b"safety");
                        assert(b"safety"@ =~= ckc_spec::v1text::ascii("safety"@));
                        reveal_strlit("admission");
                        reveal_byteslit(b"admission");
                        assert(b"admission"@ =~= ckc_spec::v1text::ascii("admission"@));
                    }
                    let k = push_literal_atom(arena, b"safety", Ghost("safety"@));
                    let ghost n2 = arena.nodes@;
                    proof {
                        reveal(root_ok);
                    }
                    let root = push_literal_comp2(
                        arena,
                        b"admission",
                        Ghost("admission"@),
                        k,
                        c,
                        Ghost(atom("safety"@)),
                        Ghost(clause_term(cref)),
                    );
                    let ghost n3 = arena.nodes@;
                    let ghost r = Refusal::Admission(false, cref);
                    let o = ta_out(arena, root, Ghost(r));
                    proof {
                        assert(mp_out(MpOutcome::Refused(r)) == o@);
                        crate::k2_load::prefix_chain(n0, n1, n2);
                        crate::k2_load::prefix_chain(n0, n2, n3);
                        crate::k2_load::prefix_chain(n0, n3, arena.nodes@);
                    }
                    o
                },
                crate::mc_admit::EAdmitKind::Patient => {
                    proof {
                        reveal_strlit("namespace_collision");
                        reveal_byteslit(b"namespace_collision");
                        assert(b"namespace_collision"@ =~= ckc_spec::v1text::ascii(
                            "namespace_collision"@,
                        ));
                    }
                    let root = push_literal_comp1(
                        arena,
                        b"namespace_collision",
                        Ghost("namespace_collision"@),
                        c,
                        Ghost(clause_term(cref)),
                    );
                    let ghost n2 = arena.nodes@;
                    let ghost r = Refusal::NamespaceCollision(cref);
                    let o = ta_out(arena, root, Ghost(r));
                    proof {
                        assert(mp_out(MpOutcome::Refused(r)) == o@);
                        crate::k2_load::prefix_chain(n0, n1, n2);
                        crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
                    }
                    o
                },
            }
        },
        crate::mc_check::EMcFail::TermSize => {
            let k = EResource::TermSize;
            let root = resource_root(arena, &k);
            let ghost n1 = arena.nodes@;
            proof {
                reveal_strlit("indeterminate");
                reveal_byteslit(b"indeterminate");
                assert(b"indeterminate"@ =~= ckc_spec::v1text::ascii("indeterminate"@));
            }
            let err = error_line_at(
                arena,
                root,
                b"indeterminate",
                Ghost("indeterminate"@),
                Ghost(resource_term(Resource::TermSize)),
            );
            let o = EOut { rc: 3, out: Vec::new(), err };
            proof {
                reveal(mp_out);
                reveal(indeterminate);
                reveal(reject);
                assert(mp_out(MpOutcome::Indeterminate(Resource::TermSize)) == o@);
                crate::k2_load::prefix_chain(n0, n1, arena.nodes@);
            }
            o
        },
        crate::mc_check::EMcFail::Question(item) => {
            let (n, is_row) = match item {
                EMcItem::Row(n) => (n, true),
                EMcItem::Goal(n) => (n, false),
                _ => (0usize, false),
            };
            proof {
                reveal_strlit("question");
                reveal_byteslit(b"question");
                assert(b"question"@ =~= ckc_spec::v1text::ascii("question"@));
                reveal_strlit("row");
                reveal_byteslit(b"row");
                assert(b"row"@ =~= ckc_spec::v1text::ascii("row"@));
                reveal_strlit("goal");
                reveal_byteslit(b"goal");
                assert(b"goal"@ =~= ckc_spec::v1text::ascii("goal"@));
            }
            if is_row {
                let inner = int_in(arena, n, b"row", Ghost("row"@));
                let ghost n1 = arena.nodes@;
                let ghost it = comp1("row"@, Term::Int(n as int));
                let root = push_literal_comp1(
                    arena,
                    b"question",
                    Ghost("question"@),
                    inner,
                    Ghost(it),
                );
                let ghost n2 = arena.nodes@;
                let ghost r = McRefusal::Row(n as nat);
                let o = mc_out(arena, root, Ghost(r));
                proof {
                    assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                    crate::k2_load::prefix_chain(n0, n1, n2);
                    crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
                }
                o
            } else {
                let inner = int_in(arena, n, b"goal", Ghost("goal"@));
                let ghost n1 = arena.nodes@;
                let ghost it = comp1("goal"@, Term::Int(n as int));
                let root = push_literal_comp1(
                    arena,
                    b"question",
                    Ghost("question"@),
                    inner,
                    Ghost(it),
                );
                let ghost n2 = arena.nodes@;
                let ghost r = McRefusal::Goal(n as nat);
                let o = mc_out(arena, root, Ghost(r));
                proof {
                    assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                    crate::k2_load::prefix_chain(n0, n1, n2);
                    crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
                }
                o
            }
        },
        crate::mc_check::EMcFail::Identity => {
            proof {
                reveal_strlit("composition");
                reveal_byteslit(b"composition");
                assert(b"composition"@ =~= ckc_spec::v1text::ascii("composition"@));
                reveal_strlit("identity");
                reveal_byteslit(b"identity");
                assert(b"identity"@ =~= ckc_spec::v1text::ascii("identity"@));
            }
            let leaf = push_literal_atom(arena, b"composition", Ghost("composition"@));
            let ghost n1 = arena.nodes@;
            let root = push_literal_comp1(
                arena,
                b"identity",
                Ghost("identity"@),
                leaf,
                Ghost(atom("composition"@)),
            );
            let ghost n2 = arena.nodes@;
            let ghost r = McRefusal::Identity;
            let o = mc_out(arena, root, Ghost(r));
            proof {
                assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                crate::k2_load::prefix_chain(n0, n1, n2);
                crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
            }
            o
        },
        crate::mc_check::EMcFail::Unclaimed(i) => {
            let fact = d.m.facts[i];
            proof {
                assert(crate::mc_model::model_ok(arena.nodes@, &d.m));
                reveal(root_ok);
            }
            let ghost ft = arena@[fact as int];
            proof {
                reveal_strlit("fact");
                reveal_byteslit(b"fact");
                assert(b"fact"@ =~= ckc_spec::v1text::ascii("fact"@));
                reveal_strlit("coverage");
                reveal_byteslit(b"coverage");
                assert(b"coverage"@ =~= ckc_spec::v1text::ascii("coverage"@));
            }
            let inner = push_literal_comp1(arena, b"fact", Ghost("fact"@), fact, Ghost(ft));
            let ghost n1 = arena.nodes@;
            let root = push_literal_comp1(
                arena,
                b"coverage",
                Ghost("coverage"@),
                inner,
                Ghost(comp1("fact"@, ft)),
            );
            let ghost n2 = arena.nodes@;
            let ghost r = McRefusal::UnclaimedFact(ft);
            let o = mc_out(arena, root, Ghost(r));
            proof {
                assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                crate::k2_load::prefix_chain(n0, n1, n2);
                crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
            }
            o
        },
        crate::mc_check::EMcFail::ClaimOutside(k) => {
            let k1 = plus_one(k);
            proof {
                reveal_strlit("claim");
                reveal_byteslit(b"claim");
                assert(b"claim"@ =~= ckc_spec::v1text::ascii("claim"@));
                reveal_strlit("coverage");
                reveal_byteslit(b"coverage");
                assert(b"coverage"@ =~= ckc_spec::v1text::ascii("coverage"@));
            }
            let inner = int_in(arena, k1, b"claim", Ghost("claim"@));
            let ghost n1 = arena.nodes@;
            let root = push_literal_comp1(
                arena,
                b"coverage",
                Ghost("coverage"@),
                inner,
                Ghost(comp1("claim"@, Term::Int(k1 as int))),
            );
            let ghost n2 = arena.nodes@;
            let ghost r = McRefusal::ClaimOutside(k1 as nat);
            let o = mc_out(arena, root, Ghost(r));
            proof {
                assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                crate::k2_load::prefix_chain(n0, n1, n2);
                crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
            }
            o
        },
        crate::mc_check::EMcFail::Claim(k) => {
            let k1 = plus_one(k);
            proof {
                reveal_strlit("claim");
                reveal_byteslit(b"claim");
                assert(b"claim"@ =~= ckc_spec::v1text::ascii("claim"@));
            }
            let root = int_in(arena, k1, b"claim", Ghost("claim"@));
            let ghost n1 = arena.nodes@;
            let ghost r = McRefusal::Claim(k1 as nat);
            let o = mc_out(arena, root, Ghost(r));
            proof {
                assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                crate::k2_load::prefix_chain(n0, n1, arena.nodes@);
            }
            o
        },
        crate::mc_check::EMcFail::Closure { clause, head } => {
            let ghost a0 = arena.nodes@;
            let ghost ht = arena@[head as int];
            let (docid, ordinal) = if clause < d.prog.doc.len() && clause < d.prog.ordinal.len() {
                (docid_of(d, d.prog.doc[clause]), d.prog.ordinal[clause])
            } else {
                (Vec::new(), 0usize)
            };
            let c = clause_root(arena, &docid, ordinal);
            let ghost n1 = arena.nodes@;
            let ghost cref = ClauseRef { docid: docid@, ordinal: ordinal as nat };
            proof {
                reveal(root_ok);
                kept(a0, arena, head);
                reveal_strlit("closure");
                reveal_byteslit(b"closure");
                assert(b"closure"@ =~= ckc_spec::v1text::ascii("closure"@));
            }
            let root = push_literal_comp2(
                arena,
                b"closure",
                Ghost("closure"@),
                c,
                head,
                Ghost(clause_term(cref)),
                Ghost(ht),
            );
            let ghost n2 = arena.nodes@;
            let ghost r = McRefusal::Closure(cref, ht);
            let o = mc_out(arena, root, Ghost(r));
            proof {
                assert(mp_out(MpOutcome::RefusedMc(r)) == o@);
                crate::k2_load::prefix_chain(n0, n1, n2);
                crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
            }
            o
        },
    }
}

// D3's verified rows over the checked composition: `model`'s listing lines | `model-check`'s
// meter over n documents.
pub fn verified_out(
    arena: &ETermArena,
    d: &crate::mc_check::EMcDecoded,
    Ghost(model): Ghost<Seq<Seq<u8>>>,
    meter: bool,
    n: usize,
) -> (r: (EOut, Ghost<Seq<Term>>))
    requires
        arena_ok(arena),
        crate::mc_check::decoded_ok(arena.nodes@, d),
        terms_decode(model, d.m.ms@),
    ensures
        r.0.rc == 0,
        model_listing(model, r.1@),
        meter ==> r.0@ == mp_out(MpOutcome::Meter(n as nat, r.1@.len())),
        !meter ==> r.0@ == mp_out(MpOutcome::Model(r.1@)),
{
    let sorted = listing(arena, d);
    let ghost rr = crate::k2_sort::root_terms(arena, sorted@);
    let out = if meter {
        meter_out(n, sorted.len())
    } else {
        lines_out(arena, &sorted)
    };
    let o = EOut { rc: 0, out, err: Vec::new() };
    proof {
        assert(terms_decode(model, d.m.ms@));
        assert(model_listing(model, rr));
        reveal(mp_out);
        reveal(ok);
        if meter {
            assert(mp_out(MpOutcome::Meter(n as nat, rr.len())) == o@);
        } else {
            assert(mp_out(MpOutcome::Model(rr)) == o@);
        }
    }
    (o, Ghost(rr))
}

// `model <question>`'s verified row: mc D7's answers file over the result root.
pub fn answers_out(
    arena: &mut ETermArena,
    qy: &crate::k2_answers::EQuery,
    qsha: &[u8],
    result: usize,
) -> (o: EOut)
    requires
        root_ok(old(arena), result),
        qy.qid@ == qy.file@.qid,
    ensures
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        o@ == mp_out(
            MpOutcome::Answers(
                ckc_spec::v1text::AnswersFile {
                    qid: qy.file@.qid,
                    qsha: qsha@,
                    result: old(arena)@[result as int],
                },
            ),
        ),
{
    let ghost t = arena@[result as int];
    let o = crate::k2_answers::print_answers_exec(arena, qy.qid.as_slice(), qsha, result);
    proof {
        reveal(mp_out);
        assert(mp_out(
            MpOutcome::Answers(
                ckc_spec::v1text::AnswersFile { qid: qy.file@.qid, qsha: qsha@, result: t },
            ),
        ) == o@);
    }
    o
}

// answers_verified from its witnesses (mc_check::answer_verified_intro's pattern: custody's match
// + the existential, out of the driver's context).
pub proof fn answers_verified_intro(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    slice: ISet<nat>,
    model: Seq<Seq<u8>>,
    cert: CertText,
    query: Src,
    qsha: Seq<u8>,
    o: Out,
    qf: ckc_spec::v1text::QueryFile,
    rows: Seq<Term>,
    t: Term,
)
    requires
        ckc_spec::answers::custody(query) == Result::<
            (ckc_spec::v1text::QueryFile, Seq<Term>),
            Out,
        >::Ok((qf, rows)),
        answer_verified(
            docs,
            facts,
            patient,
            identity,
            slice,
            model,
            cert,
            query,
            ckc_spec::v1text::term_bytes(t),
        ),
        o == mp_out(
            MpOutcome::Answers(ckc_spec::v1text::AnswersFile { qid: qf.qid, qsha, result: t }),
        ),
    ensures
        answers_verified(docs, facts, patient, identity, slice, model, cert, query, qsha, o),
{
    assert(answer_verified(
        docs,
        facts,
        patient,
        identity,
        slice,
        model,
        cert,
        query,
        ckc_spec::v1text::term_bytes(t),
    ) && o == mp_out(
        MpOutcome::Answers(ckc_spec::v1text::AnswersFile { qid: qf.qid, qsha, result: t }),
    ));
}

// Contract mp (staged core): the kernel rows behind `contract::mp_*`.
pub fn model_check_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<Vec<u8>>,
    cert: &EMcCertificate,
) -> (r: Result<EOut, EMcInput>)
    ensures
        r matches Result::Ok(o) ==> d2_row(o@) && (o.rc == 0 ==> model_check_verified(
            bytes_seq(docs@),
            bytes_seq(facts@),
            patient as nat,
            identity@,
            bytes_seq(model@),
            cert@,
            o@,
        )),
{
    let mut arena = empty_arena();
    let whole: Option<Vec<usize>> = None;
    match crate::mc_check::check_model_core(
        &mut arena,
        docs,
        facts,
        patient,
        identity,
        &whole,
        model,
        cert,
    ) {
        Err(e) => Err(e),
        Ok((d, Some(f))) => {
            proof {
                assert(crate::mc_model::model_ok(arena.nodes@, &d.m));
            }
            Ok(render_fail(&mut arena, &d, f))
        },
        Ok((d, None)) => {
            let sorted = listing(&arena, &d);
            let out = meter_out(docs.len(), sorted.len());
            let o = EOut { rc: 0, out, err: Vec::new() };
            proof {
                let rr = crate::k2_sort::root_terms(&arena, sorted@);
                assert(terms_decode(bytes_seq(model@), d.m.ms@));
                assert(model_listing(bytes_seq(model@), rr));
                assert(bytes_seq(docs@).len() == docs@.len());
                reveal(mp_out);
                reveal(ok);
                assert(mp_out(MpOutcome::Meter(bytes_seq(docs@).len(), rr.len())) == o@);
            }
            Ok(o)
        },
    }
}

pub fn model_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<Vec<u8>>,
    cert: &EMcCertificate,
) -> (r: Result<EOut, EMcInput>)
    ensures
        r matches Result::Ok(o) ==> d2_row(o@) && (o.rc == 0 ==> model_verified(
            bytes_seq(docs@),
            bytes_seq(facts@),
            patient as nat,
            identity@,
            bytes_seq(model@),
            cert@,
            o@,
        )),
{
    let mut arena = empty_arena();
    let whole: Option<Vec<usize>> = None;
    match crate::mc_check::check_model_core(
        &mut arena,
        docs,
        facts,
        patient,
        identity,
        &whole,
        model,
        cert,
    ) {
        Err(e) => Err(e),
        Ok((d, Some(f))) => {
            proof {
                assert(crate::mc_model::model_ok(arena.nodes@, &d.m));
            }
            Ok(render_fail(&mut arena, &d, f))
        },
        Ok((d, None)) => {
            let sorted = listing(&arena, &d);
            let out = lines_out(&arena, &sorted);
            let o = EOut { rc: 0, out, err: Vec::new() };
            proof {
                let rr = crate::k2_sort::root_terms(&arena, sorted@);
                assert(terms_decode(bytes_seq(model@), d.m.ms@));
                assert(model_listing(bytes_seq(model@), rr));
                reveal(mp_out);
                reveal(ok);
                assert(mp_out(MpOutcome::Model(rr)) == o@);
            }
            Ok(o)
        },
    }
}

pub fn answer_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    slice: &Vec<usize>,
    model: &Vec<Vec<u8>>,
    cert: &EMcCertificate,
    query: &ESrc,
    qsha: &[u8],
) -> (r: Result<EOut, EMcInput>)
    ensures
        r matches Result::Ok(o) ==> d2_row(o@) && (o.rc == 0 ==> answers_verified(
            bytes_seq(docs@),
            bytes_seq(facts@),
            patient as nat,
            identity@,
            slice_set(slice@),
            bytes_seq(model@),
            cert@,
            query@,
            qsha@,
            o@,
        )),
{
    let mut arena = empty_arena();
    match crate::mc_check::answer_core(
        &mut arena,
        docs,
        facts,
        patient,
        identity,
        slice,
        model,
        cert,
        query,
    ) {
        Err(e) => Err(e),
        Ok((_qy, _rows, d, Err(f))) => {
            proof {
                assert(crate::mc_model::model_ok(arena.nodes@, &d.m));
            }
            Ok(render_fail(&mut arena, &d, f))
        },
        Ok((qy, rows, _d, Ok(result))) => {
            let ghost t = arena@[result as int];
            let o = crate::k2_answers::print_answers_exec(
                &mut arena,
                qy.qid.as_slice(),
                qsha,
                result,
            );
            proof {
                let a = ckc_spec::v1text::AnswersFile { qid: qy.file@.qid, qsha: qsha@, result: t };
                reveal(mp_out);
                assert(mp_out(MpOutcome::Answers(a)) == o@);
                answers_verified_intro(
                    bytes_seq(docs@),
                    bytes_seq(facts@),
                    patient as nat,
                    identity@,
                    slice_set(slice@),
                    bytes_seq(model@),
                    cert@,
                    query@,
                    qsha@,
                    o@,
                    qy.file@,
                    rows@,
                    t,
                );
            }
            Ok(o)
        },
    }
}

// R8: D1's load stage (the shell then reads `model-check`'s files, then asks `admit_impl`).
pub fn load_impl(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (r: Option<EOut>)
    requires
        cells_ok(m@, srcs(pls@), srcs(pys@)),
    ensures
        r matches Some(o) ==> load_out(mpath@, m@, srcs(pls@), srcs(pys@)) == Some(o@),
        r is None ==> load_out(mpath@, m@, srcs(pls@), srcs(pys@)) is None,
{
    let rows = match crate::k2_load::manifest_stage_exec(mpath, m, pls, pys) {
        Err(out) => return Some(out),
        Ok(rows) => rows,
    };
    let mut arena = empty_arena();
    match crate::k2_load::composition_exec(&mut arena, &rows, pls) {
        Err(out) => Some(out),
        Ok(_) => None,
    }
}

// R8: mc's stages over an empty model, certificate + slice. Admission, the question stage + the
// kernel's term-size trip there end the run before the producer (D2's bytes); a later stage's
// failure over those empty inputs says nothing of the producer's model ⇒ None.
pub fn admit_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    query: &Option<ESrc>,
) -> (r: Result<Option<EOut>, EMcInput>)
    ensures
        r matches Ok(Some(o)) ==> d2_row(o@) && o.rc != 0,
{
    let mut arena = empty_arena();
    let model: Vec<Vec<u8>> = Vec::new();
    let cert = EMcCertificate { identity: Vec::new(), claims: Vec::new() };
    let none: Vec<usize> = Vec::new();
    let (d, f) = match query {
        None => {
            let slice = Some(none);
            match crate::mc_check::check_model_core(
                &mut arena,
                docs,
                facts,
                patient,
                identity,
                &slice,
                &model,
                &cert,
            ) {
                Err(e) => return Err(e),
                Ok(x) => x,
            }
        },
        Some(q) => match crate::mc_check::answer_core(
            &mut arena,
            docs,
            facts,
            patient,
            identity,
            &none,
            &model,
            &cert,
            q,
        ) {
            Err(e) => return Err(e),
            Ok((_qy, _rows, d, Err(f))) => (d, Some(f)),
            Ok((_qy, _rows, d, Ok(_root))) => (d, None),
        },
    };
    match f {
        Some(f) => {
            let early = match &f {
                crate::mc_check::EMcFail::Admission { .. } => true,
                crate::mc_check::EMcFail::TermSize => true,
                crate::mc_check::EMcFail::Question(_) => true,
                _ => false,
            };
            if early {
                Ok(Some(render_fail(&mut arena, &d, f)))
            } else {
                Ok(None)
            }
        },
        None => Ok(None),
    }
}

pub fn indeterminate_impl(k: &EResource) -> (o: EOut)
    ensures
        o@ == mp_out(MpOutcome::Indeterminate(k@)),
{
    let mut arena = empty_arena();
    let root = resource_root(&mut arena, k);
    proof {
        reveal_strlit("indeterminate");
        reveal_byteslit(b"indeterminate");
        assert(b"indeterminate"@ =~= ckc_spec::v1text::ascii("indeterminate"@));
        reveal(ckc_spec::v1text::ascii);
    }
    let err = error_line_of(
        ERooted { arena, root },
        b"indeterminate",
        Ghost("indeterminate"@),
        Ghost(resource_term(k@)),
    );
    proof {
        reveal(mp_out);
        reveal(indeterminate);
        reveal(reject);
    }
    EOut { rc: 3, out: Vec::new(), err }
}

pub fn producer_impl(k: &EProducerKind) -> (o: EOut)
    ensures
        o@ == mp_out(MpOutcome::Producer(k@)),
{
    let mut arena = empty_arena();
    let kind = producer_kind_root(&mut arena, k);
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
        Ghost(producer_kind_term(k@)),
    );
    proof {
        reveal_strlit("indeterminate");
        reveal_byteslit(b"indeterminate");
        assert(b"indeterminate"@ =~= ckc_spec::v1text::ascii("indeterminate"@));
    }
    let err = error_line_of(
        ERooted { arena, root },
        b"indeterminate",
        Ghost("indeterminate"@),
        Ghost(comp1("model_producer"@, producer_kind_term(k@))),
    );
    proof {
        reveal(mp_out);
        reveal(reject);
    }
    EOut { rc: 3, out: Vec::new(), err }
}

} // verus!
