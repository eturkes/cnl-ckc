% cdc2022-opioid-s20-14.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
:- multifile(guideline_schema_version/1).
:- discontiguous(guideline_schema_version/1).
:- multifile(guideline_document/4).
:- discontiguous(guideline_document/4).
:- multifile(guideline_entity/4).
:- discontiguous(guideline_entity/4).
:- multifile(guideline_cardinality/5).
:- discontiguous(guideline_cardinality/5).
:- multifile(guideline_event/3).
:- discontiguous(guideline_event/3).
:- multifile(guideline_arg/4).
:- discontiguous(guideline_arg/4).
:- multifile(guideline_pp/4).
:- discontiguous(guideline_pp/4).
:- multifile(guideline_property/4).
:- discontiguous(guideline_property/4).
:- multifile(guideline_operator/3).
:- discontiguous(guideline_operator/3).
:- multifile(guideline_interval/6).
:- discontiguous(guideline_interval/6).
:- multifile(guideline_recurrence/4).
:- discontiguous(guideline_recurrence/4).
:- multifile(guideline_frequency/5).
:- discontiguous(guideline_frequency/5).
:- multifile(guideline_order/4).
:- discontiguous(guideline_order/4).
:- multifile(guideline_recurrence_window/7).
:- discontiguous(guideline_recurrence_window/7).
:- multifile(guideline_range/3).
:- discontiguous(guideline_range/3).
:- multifile(guideline_grade/5).
:- discontiguous(guideline_grade/5).
:- multifile(guideline_preference/4).
:- discontiguous(guideline_preference/4).
:- multifile(guideline_qualifier/4).
:- discontiguous(guideline_qualifier/4).
:- multifile(guideline_unit/3).
:- discontiguous(guideline_unit/3).
:- multifile(guideline_exclusion/1).
:- discontiguous(guideline_exclusion/1).
:- multifile(guideline_supersession/4).
:- discontiguous(guideline_supersession/4).
:- multifile(guideline_evaluation_date/1).
:- discontiguous(guideline_evaluation_date/1).
:- multifile(guideline_judgment/3).
:- discontiguous(guideline_judgment/3).
:- multifile(guideline_extent/2).
:- discontiguous(guideline_extent/2).
guideline_schema_version(2).
guideline_document('cdc2022-opioid-s20-14',ace_sha256(b25a571542099835d0dc21e067f1edba54e14c1a00a0366d8ddf0a4d36158749),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every diagnosis can help an intervention-identification for a pain-reversal-amelioration-or-worsening-prevention for a function-improvement.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),can) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(2),[A]),'intervention-identification',countable) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(3),[A]),'pain-reversal-amelioration-or-worsening-prevention',countable) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(4),[A]),'function-improvement',countable) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(4),[A]),na,eq,1) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(5),[A]),help) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(5),[A]),1,A) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(5),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(2),[A])) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(5),[A]),for,'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(4),[A])) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s20-14',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(5),[A]),for,'$guideline_id'(product,'cdc2022-opioid-s20-14',1,ref(3),[A])) :- guideline_entity(actual,A,diagnosis,countable), guideline_cardinality(actual,A,na,eq,1).
% S2: A pain-and-function-intervention-example includes a post-traumatic-injury-surgical-repair-example and includes an ankle-sprain-recurrence-preventing-bracing-example and includes a fracture-immobilization-example and includes a swelling-reducing-ice-or-elevation-example and includes a function-maintaining-early-mobilization-example.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[]),'pain-and-function-intervention-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[]),na,eq,1).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(2),[]),'post-traumatic-injury-surgical-repair-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(2),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(3),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(2),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(4),[]),'ankle-sprain-recurrence-preventing-bracing-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(4),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(5),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(5),[]),1,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(5),[]),2,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(4),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(6),[]),'fracture-immobilization-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(6),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(7),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(7),[]),1,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(7),[]),2,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(6),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(8),[]),'swelling-reducing-ice-or-elevation-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(8),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(9),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(9),[]),1,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(9),[]),2,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(8),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(10),[]),'function-maintaining-early-mobilization-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(10),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(11),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(11),[]),1,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(11),[]),2,'$guideline_id'(product,'cdc2022-opioid-s20-14',2,ref(10),[])).
