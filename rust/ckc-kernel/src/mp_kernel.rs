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
        root_ok(final(arena), root),
        final(arena)@[root as int] == resource_term(k@),
{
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

// Contract mp (staged core): the kernel rows behind `contract::mp_*`.
// Seed (rust.md kernel unit flow): each `assert(false)` = one open obligation.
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
    proof {
        assert(false);
    }
    Result::Err(EMcInput::Document(0))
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
    proof {
        assert(false);
    }
    Result::Err(EMcInput::Document(0))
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
    proof {
        assert(false);
    }
    Result::Err(EMcInput::Document(0))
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
