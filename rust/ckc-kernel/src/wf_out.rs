use crate::k2_reject::{
    empty_arena, one_child, push_named_atom, push_named_comp, push_usize_int, two_children,
};
use crate::k2_term::{ETermArena, term_line};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, root_ok};
use ckc_spec::replay::*;
use ckc_spec::term::Term;
use ckc_spec::wfm::*;
use vstd::prelude::*;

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

} // verus!
