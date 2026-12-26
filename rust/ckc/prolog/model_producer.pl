% The untrusted producer of "ckc v1 model" (contract wfc D11) for SWI-Prolog 11.0.4: it lists the
% statements of a composition, or answers one question over them. ckc's verified kernel compares
% every byte with its own result, so a defect here can lose an answer, never forge one.
%   swipl <flags> -s model_producer.pl -g ckc_model_main -t 'halt(9)' -- once <paths> <output> [<question> <sha256>]
%   swipl <flags> -s model_producer.pl -g ckc_model_main -t 'halt(9)' -- serve <paths>
% <paths> = one path a line: schema.pl, then the documents in load order. "serve" says ok once they
% are loaded, then answers each request line
%   <output> TAB <question> TAB <sha256> { TAB <patient document> }    (no question = two empty fields)
% by ok | ckc_model_producer(<kind>). and forgets the request's documents + every table.
:- module(ckc_model, [ckc_model_main/0]).
:- use_module(library(apply)).
:- use_module(library(lists)).
:- use_module(library(readutil)).
:- dynamic mine/1, guard/1, negations/1, wide/1.

schema(guideline_schema_version, 1).
schema(guideline_document, 4).
schema(guideline_entity, 4).
schema(guideline_cardinality, 5).
schema(guideline_event, 3).
schema(guideline_arg, 4).
schema(guideline_pp, 4).
schema(guideline_property, 4).
schema(guideline_operator, 3).
schema(guideline_interval, 6).
schema(guideline_recurrence, 4).
schema(guideline_frequency, 5).
schema(guideline_order, 4).
schema(guideline_recurrence_window, 7).
schema(guideline_range, 3).
schema(guideline_grade, 5).
schema(guideline_preference, 4).
schema(guideline_qualifier, 4).
schema(guideline_unit, 3).
schema(guideline_exclusion, 1).
schema(guideline_supersession, 4).
schema(guideline_evaluation_date, 1).
schema(guideline_judgment, 3).
schema(guideline_extent, 2).

% The predicates of schema.pl that a condition calls.
builtin(guideline_satisfies, 4).
builtin(guideline_satisfies, 6).
builtin(guideline_product, 6).
builtin(guideline_quotient, 6).

ckc_model_main :-
    current_prolog_flag(argv, Argv),
    append(_, [Mode|Args], Argv),
    memberchk(Mode, [once, serve]),
    !,
    declare,
    run(Mode, Args).

run(once, [Paths, Out|Ask]) :-
    load_paths(Paths),
    reply(Out, Ask, [], Reply),
    (   Reply == ok
    ->  halt(0)
    ;   format(user_error, '~w~n', [Reply]),
        halt(1)
    ).
run(serve, [Paths]) :-
    set_stream(user_input, encoding(utf8)),
    load_paths(Paths),
    warm,
    say(ok),
    repeat,
    read_line_to_string(user_input, Line),
    (   Line == end_of_file
    ->  !, halt(0)
    ;   atomic_list_concat([Out, Query, Sha|Docs], '\t', Line),
        ( Query == '' -> Ask = [] ; Ask = [Query, Sha] ),
        reply(Out, Ask, Docs, Reply),
        say(Reply),
        fail
    ).

% SWI-Prolog indexes a relation at its first call: the knowledge base's own statements, listed once
% + forgotten, move that cost from the first request into the load.
warm :-
    catch(( exclusions, ignore(( statement(_), fail )) ), _, true),
    forget.

say(Reply) :-
    format('~w~n', [Reply]),
    flush_output.

% --- the knowledge base ---
declare :-
    forall(schema(F, A), ( dynamic(user:F/A), table(user:F/A) )),
    dynamic(user:'$ckc_naf'/2), table(user:'$ckc_naf'/2),
    dynamic(user:'$ckc_arg'/5), dynamic(user:'$ckc_cardinality'/6),
    assertz(user:(guideline_arg(C, I, N, V) :- ckc_model:key(I, K), '$ckc_arg'(K, C, I, N, V))),
    assertz(user:(guideline_cardinality(C, I, U, R, N) :-
                      ckc_model:key(I, K), '$ckc_cardinality'(K, C, I, U, R, N))),
    retractall(negations(_)), assertz(negations(0)).

load_paths(Paths) :-
    setup_call_cleanup(open(Paths, read, S, [encoding(utf8)]),
                       ( read_line_to_string(S, Schema),
                         load_files(user:Schema, [silent(true)]),
                         load_lines(S) ),
                       close(S)),
    ( zero_code -> assertz(wide(base)) ; true ).

load_lines(S) :-
    repeat,
    read_line_to_string(S, Path),
    (   Path == end_of_file
    ->  !
    ;   load_document(Path, base),
        fail
    ).

load_document(Path, Owner) :-
    setup_call_cleanup(open(Path, read, S, [encoding(utf8)]),
                       ( load_clauses(S, Owner), measure(S, Path, Owner) ),
                       close(S)).

% A text with a character past ASCII, read to its end, has more bytes than characters. Its atoms
% need `spell`, and so does one with a zero code. That costs a call for each term of the output, so
% every other composition does without.
measure(S, Path, Owner) :-
    character_count(S, Characters),
    size_file(Path, Bytes),
    ( ( Characters < Bytes ; Owner == request, zero_code(Path) ) -> assertz(wide(Owner)) ; true ).

% A request's few texts are searched; for the knowledge base one walk over the atoms costs less.
zero_code(Path) :-
    read_file_to_string(Path, Text, [encoding(octet)]),
    sub_string(Text, _, _, _, "\\u0000").

zero_code :- current_atom(A), sub_string(A, _, _, _, "\u0000"), !.

load_clauses(S, Owner) :-
    repeat,
    read_term(S, T, [module(user)]),
    (   T == end_of_file
    ->  !
    ;   add(T, Owner),
        fail
    ).

add(T, Owner) :-
    (   nonvar(T), T = (:- _)
    ->  true
    ;   nonvar(T), T = (H :- B)
    ->  head(H),
        conjuncts(B, Gs, []),
        maplist(item, Gs),
        negations(Gs, [], H, Cs, Owner),
        conjunction(Cs, C),
        keyed(H, K),
        keep((K :- C), Owner)
    ;   head(T),
        keyed(T, K),
        keep(K, Owner)
    ).

% --- the closed form ---
% SWI-Prolog runs a clause body as code, + these files are read after ckc's kernel checked them (a
% request's documents: perhaps never). A clause or a question that names another predicate than the
% schema's + the built-ins' ends the process before it is stored or called.
head(H) :- ( callable(H), functor(H, F, A), schema(F, A) -> true ; foreign ).

item(G) :- nonvar(G), G = (\+ N), !, conjuncts(N, Ns, []), maplist(goal, Ns).
item(G) :- goal(G).

goal(G) :- ( callable(G), functor(G, F, A), ( schema(F, A) ; builtin(F, A) ) -> true ; foreign ).

foreign :-
    format(user_error, 'ckc_model_producer(foreign).~n', []),
    halt(3).

keep(Clause, base) :- assertz(user:Clause).
keep(Clause, request) :- assertz(user:Clause, Ref), assertz(mine(Ref)).

% SWI-Prolog's clause index sees an identity as its functor alone: the flat prefix of the identity
% becomes the first argument of the two largest relations.
keyed(guideline_arg(C, I, N, V), '$ckc_arg'(K, C, I, N, V)) :- !, key(I, K).
keyed(guideline_cardinality(C, I, U, R, N), '$ckc_cardinality'(K, C, I, U, R, N)) :- !, key(I, K).
keyed(H, H).

key(I, K) :-
    (   nonvar(I), I = '$guideline_id'(A, B, S, L, _), ground(k(A, B, S, L))
    ->  term_hash(k(A, B, S, L), K)
    ;   atomic(I)
    ->  K = I
    ;   true
    ).

% --- negation ---
% tnot/1 = the well-founded reading of \+ over tabled goals: \+ itself is an error over a table that is
% still open when a call reaches its own negation, although no fact depends on its own negation.
conjuncts(G, L, T) :- nonvar(G), G = (A, B), !, conjuncts(A, L, M), conjuncts(B, M, T).
conjuncts(G, [G|T], T).

conjunction([G], G) :- !.
conjunction([G|Gs], (G, C)) :- conjunction(Gs, C).

negations([], _, _, [], _).
negations([G|Gs], Before, H, [C|Cs], Owner) :-
    (   G = (\+ N)
    ->  term_variables(H-Before-Gs, Rest),
        negation(N, Rest, C, Owner)
    ;   C = G
    ),
    negations(Gs, [G|Before], H, Cs, Owner).

negation(N, Rest, C, Owner) :-
    term_variables(N, Vs),
    shared(Vs, Rest, Outer),
    (   N \= (_, _), Outer == Vs
    ->  functor(N, F, A),
        (   schema(F, A)
        ->  C = tnot(N),
            note(N)
        ;   C = (\+ N)
        )
    ;   retract(negations(I0)),
        I is I0 + 1,
        assertz(negations(I)),
        compound_name_arguments(V, v, Outer),
        C = tnot('$ckc_naf'(I, V)),
        keep(('$ckc_naf'(I, V) :- N), Owner)
    ).

shared([], _, []).
shared([V|Vs], Rest, Outer) :-
    (   member(R, Rest), R == V
    ->  Outer = [V|Outer1]
    ;   Outer = Outer1
    ),
    shared(Vs, Rest, Outer1).

note(guideline_exclusion(K)) :- atom(K), \+ guard(K), !, assertz(guard(K)).
note(_).

% --- one request ---
reply(Out, Ask, Docs, Reply) :-
    catch(setup_call_cleanup(true,
                             ( forall(member(D, Docs), load_document(D, request)),
                               answer(Ask, Out),
                               Reply = ok ),
                             forget),
          E,
          ( report(E, Kind) -> format(atom(Reply), 'ckc_model_producer(~w).', [Kind]) ; throw(E) )).

forget :-
    forall(retract(mine(Ref)), erase(Ref)),
    retractall(wide(request)),
    abolish_all_tables.

report(ckc_model_undefined, undefined).
report(error(resource_error(_), _), resource(memory)).

% An exclusion decides whole guidelines: its table is complete before a rule asks for it.
exclusions :- forall(guard(K), ignore(user:guideline_exclusion(K))).

answer(Ask, Out) :-
    exclusions,
    (   Ask = [Query, Sha]
    ->  question(Query, Sha, Out)
    ;   findall(G, statement(G), Raw),
        sort(Raw, Model),
        write_lines(Out, Model)
    ).

statement(G) :-
    schema(F, A),
    functor(G, F, A),
    holds(user:G).

holds(G) :-
    call_delays(G, D),
    ( D == true -> true ; throw(ckc_model_undefined) ).

question(Query, Sha, Out) :-
    setup_call_cleanup(open(Query, read, S, [encoding(utf8)]),
                       ( read_term(S, '$guideline_query'(_, Id, _, _, _), []),
                         read_term(S, '$guideline_query_projection'(goal(B), answers(As)), []),
                         read_string(S, _, _),
                         measure(S, Query, request) ),
                       close(S)),
    answer_variables(As, Vs),
    conjuncts(B, Gs, []),
    maplist(goal, Gs),
    (   Vs \== []
    ->  findall(sol(Vs), holds(user:B), Raw),
        sort(Raw, Sols),
        Result = solutions(Sols)
    ;   call_delays(user:B, true)
    ->  Result = yes
    ;   call_delays(user:B, _)
    ->  throw(ckc_model_undefined)
    ;   Result = no(finite_failure)
    ),
    format(atom(Line), '% ~w answered against the loaded composition by ckc queries; do not edit.', [Id]),
    write_file(Out, ( format('~w~n', [Line]),
                      write_line('$guideline_answers'(v1, Id, query_sha256(Sha), result(Result))) )).

answer_variables([], []).
answer_variables([answer(V, _)|As], [V|Vs]) :- answer_variables(As, Vs).

write_lines(Out, Terms) :-
    write_file(Out, forall(member(T, Terms), write_line(T))).

write_file(Out, Goal) :-
    setup_call_cleanup(open(Out, write, S, [encoding(utf8), newline(posix)]),
                       with_output(S, Goal),
                       close(S)).

with_output(S, Goal) :-
    current_output(Old),
    setup_call_cleanup(set_output(S), Goal, set_output(Old)).

write_line(T) :-
    ( wide(_) -> Spell = [portray_goal(ckc_model:spell)] ; Spell = [] ),
    write_term(T, [quoted(true), ignore_ops(true), numbervars(true), character_escapes(true)|Spell]),
    write('.'),
    nl.

% The canonical text quotes an atom with a character past ASCII + keeps that character raw, where
% SWI-Prolog's writer omits the quotes or prints an escape; a zero code is \u0000 there, \0\ in its
% writer. The other characters: its own escapes.
spell(Atom, _) :-
    atom(Atom),
    atom_codes(Atom, Codes),
    member(C, Codes),
    ( C >= 0x80 ; C =:= 0 ),
    !,
    put_char(''''),
    forall(member(Code, Codes), spell_code(Code)),
    put_char('''').

spell_code(0'\\) :- !, write('\\\\').
spell_code(0'\') :- !, write('\\''').
spell_code(C) :-
    nth0(I, [7, 8, 9, 10, 11, 12, 13], C), !,
    nth0(I, [a, b, t, n, v, f, r], E), write('\\'), write(E).
spell_code(C) :- ( C < 0x20 ; C =:= 0x7F ), !, format('\\u~|~`0t~16R~4+', [C]).
spell_code(C) :- put_code(C).
