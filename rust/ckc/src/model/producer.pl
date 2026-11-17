:- module(ckc_model_producer, [ckc_model_main/0]).
:- use_module(library(assoc)).
:- use_module(library(crypto)).
:- use_module(library(lists)).
:- use_module(library(wfs)).

% Untrusted model producer (contract mp D4a; the port of prototype/sb1/producer.prolog): it
% proposes the model + certificate, the verified checker decides. argv after `--`:
% `whole <schema> <doc>…` | `slice <identity> <schema> <slice>`; outputs = the files `model` +
% `certificate` in the cwd, nothing else.
ckc_model_main :-
    catch((current_prolog_flag(argv, Args), mp_dispatch(Args)), Error, mp_failure(Error)),
    halt.

mp_dispatch([whole, Schema|Docs]) :- !,
    mp_produce_loaded(mp_load(Schema, Docs, Clauses, Identity), Clauses, Identity).
mp_dispatch([slice, Identity, Schema, Slice]) :- !,
    mp_produce_loaded(mp_load_slice(Schema, Slice, Clauses), Clauses, Identity).
mp_dispatch(Args) :- throw(mp_error(load, usage(Args))).

:- meta_predicate mp_produce_loaded(0, -, -).
mp_produce_loaded(Loader, Clauses, Identity) :-
    mp_stage(load, Loader),
    mp_stage(eval, mp_evaluate(Model)),
    mp_stage(certificate, mp_certify(Clauses, Model, Claims)),
    mp_stage(write, mp_write_outputs(Identity, Model, Claims)).

:- meta_predicate mp_stage(+, 0).
mp_stage(Stage, Goal) :-
    catch((call(Goal) -> true ; throw(goal_failed)), Error, throw(mp_error(Stage, Error))).

% Core D4's closed report set = rc 1 + one stderr line; any other failure = rc 2, no report.
mp_failure(Error) :-
    ( Error = mp_error(_, Why) -> true ; Why = Error ),
    ( mp_report(Why, Kind)
    -> format(user_error, 'ckc_model_producer(~w).~n', [Kind]), halt(1)
    ; halt(2) ).
mp_report(undefined_answer(_, _), undefined).
mp_report(unfounded_residual(_), undefined).
mp_report(error(resource_error(R), _), resource(Kind)) :- mp_resource(R, Kind).
% MP-AMENDMENT (D5a): SWI's limit flags + their error terms = PENDING(P3); spike mapping.
mp_resource(max_integer_size, number_size) :- !.
mp_resource(R, term_size) :- memberchk(R, [max_table_subgoal_size, max_table_answer_size]), !.
mp_resource(_, memory).

mp_indicator(guideline_schema_version/1).
mp_indicator(guideline_document/4).
mp_indicator(guideline_entity/4).
mp_indicator(guideline_cardinality/5).
mp_indicator(guideline_event/3).
mp_indicator(guideline_arg/4).
mp_indicator(guideline_pp/4).
mp_indicator(guideline_property/4).
mp_indicator(guideline_operator/3).
mp_indicator(guideline_interval/6).
mp_indicator(guideline_recurrence/4).
mp_indicator(guideline_frequency/5).
mp_indicator(guideline_order/4).
mp_indicator(guideline_recurrence_window/7).
mp_indicator(guideline_range/3).
mp_indicator(guideline_grade/5).
mp_indicator(guideline_preference/4).
mp_indicator(guideline_qualifier/4).
mp_indicator(guideline_unit/3).
mp_indicator(guideline_exclusion/1).
mp_indicator(guideline_supersession/4).
mp_indicator(guideline_evaluation_date/1).

mp_literal(G) :- nonvar(G), functor(G, Name, Arity), mp_indicator(Name/Arity).
mp_builtin(G) :- nonvar(G), functor(G, Name, Arity), mp_builtin_indicator(Name, Arity).
mp_builtin_indicator(guideline_satisfies, 4).
mp_builtin_indicator(guideline_satisfies, 6).
mp_builtin_indicator(guideline_product, 6).
mp_builtin_indicator(guideline_quotient, 6).

mp_load(Schema, Docs, Clauses, Identity) :-
    ( current_prolog_flag(version_data, swi(10, 0, 2, _)) -> true
    ; throw(expected_swipl('10.0.2')) ),
    mp_reset,
    mp_identity(Schema, Docs, Identity),
    load_files(mp_world:Schema, [silent(true), if(true)]),
    mp_read_files(Docs, 1, Clauses),
    forall(member(clause(_, H, B, _), Clauses), mp_assert(mp_world, H, B)),
    ( \+ mp_world:guideline_schema_version(_) -> true
    ; setof(V, mp_world:guideline_schema_version(V), [2]) -> true
    ; throw(schema_identifier(expected(2))) ).

% The caller binds the identity + original ids (contract mp D4b); an empty slice = a complete
% empty program, not a missing output.
mp_load_slice(Schema, Slice, Clauses) :-
    ( current_prolog_flag(version_data, swi(10, 0, 2, _)) -> true
    ; throw(expected_swipl('10.0.2')) ),
    mp_reset,
    load_files(mp_world:Schema, [silent(true), if(true)]),
    setup_call_cleanup(open(Slice, read, Stream, [encoding(utf8)]),
        mp_read_slice(Stream, Clauses), close(Stream)),
    findall(Id, member(clause(Id, _, _, _), Clauses), Ids), sort(Ids, Unique),
    ( same_length(Ids, Unique) -> true ; throw(duplicate_slice_clause_id) ),
    forall(member(clause(_, H, B, _), Clauses), mp_assert(mp_world, H, B)).
mp_read_slice(Stream, Clauses) :-
    read_term(Stream, Term, [syntax_errors(error)]),
    ( Term == end_of_file -> Clauses = []
    ; nonvar(Term), Term = ckc_clause(Doc, Ordinal, Code),
      integer(Doc), Doc >= 1, integer(Ordinal), Ordinal >= 1, nonvar(Code)
    -> ( Code = (H :- B) -> true ; H = Code, B = true ),
       ( mp_literal(H) -> true ; throw(unsupported_head(Doc, Ordinal, H)) ),
       mp_nonlocal(H, B, Variables), mp_validate_body(B),
       mp_safe(B, Variables, [], Bound), term_variables(H, HeadVars), mp_bound(HeadVars, Bound),
       ( B == true, \+ ground(H) -> throw(nonground_fact(Doc, Ordinal)) ; true ),
       Clauses = [clause(Doc-Ordinal, H, B, Variables)|Rest], mp_read_slice(Stream, Rest)
    ; throw(malformed_slice_clause(Term)) ).

mp_reset :-
    abolish_all_tables,
    retractall(mp_ascii_atom(_)), retractall(mp_unicode_atom(_)),
    forall(mp_indicator(Name/Arity),
        ( functor(G, Name, Arity),
          dynamic(mp_world:Name/Arity), retractall(mp_world:G), table(mp_world:Name/Arity),
          dynamic(mp_model:Name/Arity), retractall(mp_model:G) )),
    forall((member(Module, [mp_world, mp_model]), mp_keyed(Name, Arity, Fast)),
        mp_keyed_reset(Module, Name, Arity, Fast)).

% SWI's role/count indexes scan every shard. A flat identity prefix routes
% these joins; the original arguments still decide every match, Deps included.
mp_keyed(guideline_arg, 4, guideline_arg_keyed).
mp_keyed(guideline_cardinality, 5, guideline_cardinality_keyed).
mp_keyed_reset(Module, Name, Arity, Fast) :-
    FastArity is Arity + 1, functor(Stored, Fast, FastArity),
    dynamic(Module:Fast/FastArity), retractall(Module:Stored),
    functor(H, Name, Arity), arg(2, H, Id), H =.. [Name|Args],
    Target =.. [Fast, Key|Args],
    assertz(Module:(H :- ckc_model_producer:mp_key(Id, Key), Target)).
mp_assert(Module, H, B) :-
    functor(H, Name, Arity),
    ( mp_keyed(Name, Arity, Fast)
    -> arg(2, H, Id), mp_key(Id, Key), H =.. [Name|Args],
       Stored =.. [Fast, Key|Args], assertz(Module:(Stored :- B))
    ; assertz(Module:(H :- B)) ).
mp_key(Id, Key) :-
    ( nonvar(Id), Id = '$guideline_id'(Kind, Doc, S, Slot, _), ground(Kind-Doc-S-Slot)
    -> term_hash(k(Kind, Doc, S, Slot), Key)
    ; atomic(Id) -> Key = Id
    ; true ).

% mc D4: sha256 over `schema\0<len>\0<hex>\n` + per document `file\0<len>\0<hex>\n` (content +
% order, no path); the direct-facts record never arises here (the CLI supplies none).
mp_identity(Schema, Docs, Identity) :-
    mp_record(schema, Schema, First),
    crypto_context_new(C0, [algorithm(sha256), encoding(utf8)]),
    crypto_data_context(First, C0, C1),
    mp_identity_files(Docs, C1, C), crypto_context_hash(C, Identity).
mp_identity_files([], C, C).
mp_identity_files([Path|Docs], C0, C) :-
    mp_record(file, Path, Record),
    crypto_data_context(Record, C0, C1), mp_identity_files(Docs, C1, C).
mp_record(Tag, Path, Record) :-
    size_file(Path, Size), crypto_file_hash(Path, Hash, [algorithm(sha256), encoding(octet)]),
    format(string(Record), '~w\u0000~d\u0000~w\n', [Tag, Size, Hash]).

mp_read_files([], _, []).
mp_read_files([Path|Files], Doc, Clauses) :-
    setup_call_cleanup(open(Path, read, S, [encoding(utf8)]),
        mp_read_clauses(S, Doc, 1, Clauses, Rest), close(S)),
    Next is Doc + 1, mp_read_files(Files, Next, Rest).
mp_read_clauses(S, Doc, Ordinal, Clauses, Rest) :-
    read_term(S, Term, [syntax_errors(error)]),
    ( Term == end_of_file -> Clauses = Rest
    ; var(Term) -> throw(variable_clause(Doc, Ordinal))
    ; Term = (:- Directive)
    -> ( ground(Directive), mp_declaration(Directive) -> true ; throw(unsupported_directive(Directive)) ),
       mp_read_clauses(S, Doc, Ordinal, Clauses, Rest)
    ; ( Term = (H :- B) -> true ; H = Term, B = true ),
      ( mp_literal(H) -> true ; throw(unsupported_head(Doc, Ordinal, H)) ),
      mp_nonlocal(H, B, Variables),
      mp_validate_body(B), mp_safe(B, Variables, [], Bound),
      term_variables(H, HeadVars), mp_bound(HeadVars, Bound),
      ( B == true, \+ ground(H) -> throw(nonground_fact(Doc, Ordinal)) ; true ),
      Clauses = [clause(Doc-Ordinal, H, B, Variables)|Next],
      N is Ordinal + 1, mp_read_clauses(S, Doc, N, Next, Rest) ).

mp_declaration(multifile(I)) :- mp_indicator(I).
mp_declaration(discontiguous(I)) :- mp_indicator(I).
mp_validate_body(G) :-
    ( var(G) -> throw(variable_goal)
    ; G == true -> true
    ; G = (A, B) -> mp_validate_body(A), mp_validate_body(B)
    ; G = (\+ Inner) -> mp_validate_negative(Inner)
    ; mp_literal(G) -> true
    ; mp_builtin(G) -> true
    ; throw(unsupported_goal(G)) ).
mp_validate_negative(G) :-
    ( var(G) -> throw(variable_negative_goal)
    ; G = (A, B) -> mp_validate_negative(A), mp_validate_negative(B)
    ; mp_literal(G) -> true
    ; mp_builtin(G) -> true
    ; throw(unsupported_negative_goal(G)) ).

mp_nonlocal(H, B, Variables) :-
    term_variables(H-B, All), mp_outside(B, Positive, Negations),
    term_variables(H-Positive, Outside),
    include(mp_nonlocal_var(Outside, Negations), All, Variables).
mp_outside(G, Positive, Negations) :-
    ( nonvar(G), G = (A, B)
    -> mp_outside(A, X, N1), mp_outside(B, Y, N2), Positive = [X, Y], append(N1, N2, Negations)
    ; nonvar(G), G = (\+ Inner)
    -> Positive = [], term_variables(Inner, Vs), Negations = [Vs]
    ; Positive = G, Negations = [] ).
mp_nonlocal_var(Outside, Negations, V) :-
    ( mp_same_member(V, Outside) -> true
    ; include(mp_same_member(V), Negations, Occurrences), Occurrences = [_, _|_] ).
mp_same_member(V, [W|_]) :- V == W, !.
mp_same_member(V, [_|Rest]) :- mp_same_member(V, Rest).
mp_bound(Vars, Bound) :-
    ( forall(member(V, Vars), mp_same_member(V, Bound)) -> true ; throw(unsafe_variables) ).
mp_safe(G, Nonlocal, Bound0, Bound) :-
    ( G == true -> Bound = Bound0
    ; G = (A, B) -> mp_safe(A, Nonlocal, Bound0, Bound1), mp_safe(B, Nonlocal, Bound1, Bound)
    ; G = (\+ Inner)
    -> term_variables(Inner, Vars), include(mp_same_member_in(Nonlocal), Vars, Outer),
       mp_bound(Outer, Bound0), mp_safe(Inner, Nonlocal, Bound0, _), Bound = Bound0
    ; mp_builtin(G)
    -> mp_inputs(G, Inputs), term_variables(Inputs, Vars), mp_bound(Vars, Bound0),
       term_variables(G-Bound0, Bound)
    ; term_variables(G-Bound0, Bound) ).
mp_same_member_in(Vars, V) :- mp_same_member(V, Vars).
mp_inputs(G, Inputs) :-
    ( G = guideline_product(A, B, C, D, _, _) -> Inputs = [A, B, C, D]
    ; G = guideline_quotient(A, B, C, D, _, _) -> Inputs = [A, B, C, D]
    ; Inputs = G ).

mp_evaluate(Model) :-
    findall(G,
        ( mp_indicator(Name/Arity), functor(G, Name, Arity),
          call_delays(mp_world:G, Delays),
          ( Delays == true -> true ; throw(undefined_answer(G, Delays)) ),
          ( ground(G) -> true ; throw(nonground_answer(G)) ) ), Facts),
    sort(Facts, Model).

mp_certify(Clauses, Model, Claims) :-
    forall(member(Fact, Model), mp_assert(mp_model, Fact, true)),
    maplist(mp_node, Model, Pairs), list_to_assoc(Pairs, Nodes),
    % Backtracking would undo nb_linkarg bindings. Each clause's ground batch
    % is traversed deterministically; no composition-wide instance copy stays live.
    State = agenda([], [], -1),
    include(mp_fact_clause, Clauses, Facts), maplist(mp_seed(Nodes, State), Facts),
    maplist(mp_clause_instances(Nodes, State), Clauses),
    mp_agenda(State), maplist(mp_claim(Nodes), Model, Claims).
mp_clause_instances(Nodes, State, clause(Id, H, B, Vars)) :-
    ( B == true -> true
    ; findall(instance(H, support(Id, Valuation), Unique),
          ( mp_body(B, Positive), mp_valuation(Vars, 1, Valuation),
            ( ground(H-Valuation-Positive) -> true ; throw(nonground_instance(Id)) ),
            sort(Positive, Unique) ), Instances),
      maplist(mp_register_instance(Nodes, State), Instances) ).
mp_fact_clause(clause(_, _, B, _)) :- B == true.
mp_seed(Nodes, State, clause(Id, H, true, [])) :-
    mp_ready(Nodes, State, H, support(Id, []), 0).
mp_register_instance(Nodes, State, instance(H, Support, Positive)) :-
    mp_register(Positive, Nodes, State, H, Support).
mp_node(Fact, Fact-node(unset, none, [])).
mp_body(true, []) :- !.
mp_body((A, B), Positive) :- !,
    mp_body(A, X), mp_body(B, Y), append(X, Y, Positive).
mp_body(\+ G, []) :- !, \+ mp_truth(G).
mp_body(G, []) :- mp_builtin(G), !, call(mp_world:G).
mp_body(G, [G]) :- call(mp_model:G).
mp_truth((A, B)) :- !, mp_truth(A), mp_truth(B).
mp_truth(G) :- mp_builtin(G), !, call(mp_world:G).
mp_truth(G) :- call(mp_model:G).
mp_valuation([], _, []).
mp_valuation([Value|Vars], N, [=(Key, Value)|Values]) :-
    atom_concat(v, N, Key), Next is N + 1, mp_valuation(Vars, Next, Values).

% Each positive fact owns its waiting incidences. Seeds precede level-1
% instances; settling level L adds only L+1, so FIFO preserves the heap's
% lowest-level/insertion-order choice. Duplicate heads release nothing twice.
mp_register(Positive, Nodes, State, H, Support) :-
    mp_lookup(H, Nodes, HeadNode), length(Positive, Count),
    Pending = pending(HeadNode, Support, Count, 0),
    ( Count =:= 0 -> mp_enqueue(State, 1, HeadNode, Support)
    ; mp_waiters(Positive, Nodes, Pending) ).
mp_waiters([], _, _).
mp_waiters([Fact|Facts], Nodes, Pending) :-
    mp_lookup(Fact, Nodes, Node), arg(3, Node, Waiting),
    nb_linkarg(3, Node, [Pending|Waiting]), mp_waiters(Facts, Nodes, Pending).
mp_lookup(Fact, Nodes, Node) :-
    ( get_assoc(Fact, Nodes, Node) -> true ; throw(model_not_closed(Fact)) ).
mp_ready(Nodes, State, H, Support, Level) :-
    mp_lookup(H, Nodes, Node), mp_enqueue(State, Level, Node, Support).
mp_enqueue(State, Level, Node, Support) :-
    arg(2, State, Back), nb_linkarg(2, State, [ready(Level, Node, Support)|Back]).
mp_agenda(State) :-
    arg(1, State, Front0),
    ( Front0 == []
    -> arg(2, State, Back), reverse(Back, Front),
       nb_linkarg(1, State, Front), nb_setarg(2, State, [])
    ; Front = Front0 ),
    ( Front = [ready(Level, Node, Support)|Rest]
    -> nb_linkarg(1, State, Rest), arg(3, State, Previous),
       ( Level >= Previous -> true ; throw(fifo_level_order(Previous, Level)) ),
       nb_setarg(3, State, Level),
       ( arg(1, Node, unset)
       -> nb_setarg(1, Node, Level), nb_setarg(2, Node, Support),
          arg(3, Node, Waiting),
          maplist(mp_release_at(State, Level), Waiting), nb_setarg(3, Node, [])
       ; true ),
       mp_agenda(State)
    ; true ).
mp_release_at(State, Level, Pending) :- mp_release(Pending, State, Level).
mp_release(Pending, State, Level) :-
    Pending = pending(Node, Support, Count0, Max0),
    Count is Count0 - 1, Max is max(Max0, Level),
    nb_setarg(3, Pending, Count), nb_setarg(4, Pending, Max),
    ( Count =:= 0 -> Next is Max + 1, mp_enqueue(State, Next, Node, Support) ; true ).
mp_claim(Nodes, Fact, claim(Fact, Id, Valuation, Level)) :-
    get_assoc(Fact, Nodes, node(Level, Support, _)),
    ( Level == unset -> throw(unfounded_residual(Fact))
    ; Support = support(Id, Valuation) ).

mp_write_outputs(Identity, Model, Claims) :-
    forall(member(Name, [model, certificate]),
        ( ( exists_file(Name) ; exists_directory(Name) ; catch(read_link(Name, _, _), _, fail) )
          -> throw(output_exists(Name)) ; true )),
    mp_output(model, mp_write_model(Model)),
    mp_output(certificate, mp_write_certificate(Identity, Claims)).
:- meta_predicate mp_output(+, 0).
mp_output(Name, Goal) :-
    setup_call_cleanup(open(Name, write, Stream, [encoding(utf8), newline(posix)]),
        with_output_to(Stream, Goal), close(Stream)).
mp_write_model(Model) :-
    forall(member(Fact, Model), (mp_write_term(Fact), write('.'), nl)).
mp_write_certificate(Identity, Claims) :-
    format('ckc-model-certificate v1~ncomposition ~w~n', [Identity]),
    mp_write_claims(Claims, 1).
mp_write_claims([], _).
mp_write_claims([claim(_, Doc-Ordinal, Valuation, Level)|Claims], Index) :-
    format('~d\t~d:~d\t', [Index, Doc, Ordinal]),
    mp_write_term(Valuation), format('\t~d~n', [Level]),
    Next is Index + 1, mp_write_claims(Claims, Next).

:- dynamic mp_ascii_atom/1, mp_unicode_atom/1.
mp_write_term(Term) :-
    ( mp_term_unicode(Term)
    -> write_term(Term, [quoted(true), numbervars(true), character_escapes(true),
           ignore_ops(true), portray_goal(ckc_model_producer:mp_portray)])
    ; write_term(Term, [quoted(true), numbervars(true), character_escapes(true), ignore_ops(true)]) ).
mp_term_unicode(Term) :-
    sub_term(Atom, Term), atom(Atom), mp_atom_unicode(Atom), !.
mp_atom_unicode(Atom) :-
    ( mp_ascii_atom(Atom) -> fail
    ; mp_unicode_atom(Atom) -> true
    ; atom_codes(Atom, Codes),
      ( member(C, Codes), C >= 128
      -> assertz(mp_unicode_atom(Atom))
      ; assertz(mp_ascii_atom(Atom)), fail ) ).
% v1 quotes non-ASCII atoms and keeps their Unicode scalars literal (R22).
mp_portray(Atom, _) :-
    atom(Atom), atom_codes(Atom, Codes), member(C, Codes), C >= 128, !,
    put_code(39), maplist(mp_atom_code, Codes), put_code(39).
mp_atom_code(92) :- !, write('\\\\').
mp_atom_code(39) :- !, write('\\\'').
mp_atom_code(C) :- nth0(I, [7, 8, 9, 10, 11, 12, 13], C), !,
    nth0(I, [a, b, t, n, v, f, r], E), put_code(92), write(E).
mp_atom_code(C) :- ( C < 32 ; C =:= 127 ), !, format('\\u~|~`0t~16R~4+', [C]).
mp_atom_code(C) :- put_code(C).
