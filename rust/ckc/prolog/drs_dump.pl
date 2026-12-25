% drs_dump.pl — trusted DRS driver for `ckc certify` (contract m6, R41).
% Loads only upstream APE modules from a staged tree (never the fork
% ace_to_pl.pl), reads an optional ulex then the ACE text (UTF-8; `ckc certify`
% checks both as strict UTF-8 before it runs the driver),
% parses with acetext_to_drs/8 (guessing + catching off, as the fork does),
% and prints three canonical lines under ONE numbervars pass:
%   sentences(Ss).  drs(Drs).  messages(Ms).
% A float prints as '$decimal'(Text), Text = the atom of the float's own
% printed bytes: APE's floats lose the source spelling, so the certifier
% reads a formula literal's value from the ACE line (contract da2 D2, D8).
% Usage: swipl -q -f none -F none -s drs_dump.pl -g main -t 'halt(9)' -- <stage-tree> [<ulex>] < ace.txt
:- initialization(main, main).

main :-
    current_prolog_flag(argv, Argv),
    ( Argv = [Tree|Rest] -> true ; halt(2) ),
    atom_concat(Tree, '/prolog/parser/ace_to_drs.pl', Parser),
    use_module(Parser),
    atom_concat(Tree, '/prolog/lexicon/ulex.pl', UlexMod),
    use_module(UlexMod),
    ( Rest = [Ulex] ->
        ulex:discard_ulex,
        read_file_to_string(Ulex, UText, [encoding(utf8)]),
        setup_call_cleanup(open_string(UText, US), ulex:read_ulex(US), close(US))
    ; Rest = [] -> true
    ; halt(2)
    ),
    set_stream(user_input, encoding(utf8)),
    read_stream_to_codes(user_input, Codes),
    atom_codes(Text, Codes),
    ace_to_drs:acetext_to_drs(Text, off, off, Sentences, _Trees, Drs, Messages, _Time),
    copy_term(Sentences-Drs-Messages, S0-D0-M0),
    Opts = [quoted(true), character_escapes(true), ignore_ops(true), numbervars(true), portray(true)],
    decimals(Opts, S0-D0-M0, S1-D1-M1),
    numbervars(S1-D1-M1, 0, _),
    write_term(sentences(S1), Opts), write('.'), nl,
    write_term(drs(D1), Opts), write('.'), nl,
    write_term(messages(M1), Opts), write('.'), nl,
    halt(0).

% A zero code inside quotes = \u0000 in the canonical text (v1text), \0\ in SWI-Prolog's writer.
:- multifile(user:portray/1).
user:portray(A) :-
    atom(A),
    atomic_list_concat(Parts, '\u0000', A),
    Parts = [_,_|_],
    maplist(quoted_text, Parts, Texts),
    atomic_list_concat(Texts, '\\u0000', Text),
    format('''~w''', [Text]).

% The space forces the quotes, which go again with it.
quoted_text(Part, Text) :-
    atom_concat(Part, ' ', Spaced),
    with_output_to(atom(Quoted), write_term(Spaced, [quoted(true), character_escapes(true)])),
    sub_atom(Quoted, 1, _, 2, Text).

decimals(_, T, T) :- var(T), !.
decimals(Opts, F, '$decimal'(A)) :- float(F), !, with_output_to(atom(A), write_term(F, Opts)).
decimals(_, T, T) :- atomic(T), !.
decimals(Opts, T0, T) :- T0 =.. [N|As0], maplist(decimals(Opts), As0, As), T =.. [N|As].
