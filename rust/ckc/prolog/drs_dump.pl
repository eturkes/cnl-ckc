% drs_dump.pl — trusted DRS driver for `ckc certify` (contract m6, R41).
% Loads only the APE modules of a staged tree (the parser with this fork's
% edits: vendor/ape/PROVENANCE; never the compiler ace_to_pl.pl), reads an optional ulex then the ACE text (UTF-8; `ckc certify`
% checks both as strict UTF-8 before it runs the driver),
% parses with acetext_to_drs/8 (guessing + catching off, as the fork does),
% and prints three canonical lines under ONE numbervars pass:
%   sentences(Ss).  drs(Drs).  messages(Ms).
% A text without a message whose lines are not its sentences, one for one, gets
% one here: the certifier pairs the n-th sentence with the n-th nonempty line.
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
    ace_to_drs:acetext_to_drs(Text, off, off, Sentences, _Trees, Drs, Messages0, _Time),
    placed(Messages0, Text, Sentences, Messages),
    copy_term(Sentences-Drs-Messages, S0-D0-M0),
    Opts = [quoted(true), character_escapes(true), ignore_ops(true), numbervars(true), portray(true)],
    decimals(Opts, S0-D0-M0, S1-D1-M1),
    numbervars(S1-D1-M1, 0, _),
    write_term(sentences(S1), Opts), write('.'), nl,
    write_term(drs(D1), Opts), write('.'), nl,
    write_term(messages(M1), Opts), write('.'), nl,
    halt(0).

placed([], Text, Sentences, Messages) :-
    !,
    ace_to_drs:lines_to_sentences(Text, Sentences, Misplaced),
    findall(message(error, sentence, N-'', '', 'Every line must hold one sentence.'),
        member(N, Misplaced), Messages).
placed(Messages, _, _, Messages).

% The canonical spelling (v1text, codec ruling R22) where SWI-Prolog's writer has another one: an
% atom with a code >= 0x80 or a zero code = its codes inside quotes, raw but for the escapes.
:- multifile(user:portray/1).
user:portray(A) :-
    atom(A),
    atom_codes(A, Codes),
    member(C, Codes),
    ( C >= 0x80 ; C =:= 0 ),
    !,
    put_char(''''),
    forall(member(Code, Codes), put_quoted(Code)),
    put_char('''').

put_quoted(0'\\) :- !, write('\\\\').
put_quoted(0'\') :- !, write('\\''').
put_quoted(C) :- nth0(I, [7, 8, 9, 10, 11, 12, 13], C), !,
    nth0(I, [a, b, t, n, v, f, r], E), write('\\'), write(E).
put_quoted(C) :- ( C < 0x20 ; C =:= 0x7F ), !, format('\\u~|~`0t~16R~4+', [C]).
put_quoted(C) :- put_code(C).

decimals(_, T, T) :- var(T), !.
decimals(Opts, F, '$decimal'(A)) :- float(F), !, with_output_to(atom(A), write_term(F, Opts)).
decimals(_, T, T) :- atomic(T), !.
decimals(Opts, T0, T) :- T0 =.. [N|As0], maplist(decimals(Opts), As0, As), T =.. [N|As].
