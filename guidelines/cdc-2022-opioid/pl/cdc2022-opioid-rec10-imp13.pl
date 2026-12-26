% cdc2022-opioid-rec10-imp13.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec10-imp13',ace_sha256('77d99c55fb0783191749d391607ddbe2aa488d022c908ee5c364eaf0e274e9f1'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient has an unexpected-toxicology-screening-result from a sample and the unexpected-toxicology-screening-result does not provably have an explanation then it is possible that a selective-confirmatory-test that uses the sample is warranted for the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),can) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(7),[A,B,C,D]),'selective-confirmatory-test',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(7),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(8),[A,B,C,D]),use) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(8),[A,B,C,D]),1,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(7),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(8),[A,B,C,D]),2,C) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_property('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(9),[A,B,C,D]),warranted,pos) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(10),[A,B,C,D]),be) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(10),[A,B,C,D]),1,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(7),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(10),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(9),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(10),[A,B,C,D]),applicability,warranted) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',1,ref(10),[A,B,C,D]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'unexpected-toxicology-screening-result',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,sample,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,from,C), \+ (guideline_entity(actual,E,explanation,countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,have), guideline_arg(actual,F,1,B), guideline_arg(actual,F,2,E)).
guideline_judgment('cdc2022-opioid-rec10-imp13',1,'unexpected-toxicology-screening-result').
% S2: Every selective-confirmatory-test can differentiate a specific-opioid and can differentiate an opioid-metabolite.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(1),[A]),can) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(2),[A]),'specific-opioid',countable) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(3),[A]),differentiate) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(3),[A]),1,A) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(2),[A])) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(2),[A]),can) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(4),[A]),'opioid-metabolite',countable) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(4),[A]),na,eq,1) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(5),[A]),differentiate) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(5),[A]),1,A) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec10-imp13',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(5),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',2,ref(4),[A])) :- guideline_entity(actual,A,'selective-confirmatory-test',countable), guideline_cardinality(actual,A,na,eq,1).
% S3: A selective-confirmatory-method-example includes a gas-chromatography-mass-spectrometry-example and includes a liquid-chromatography-mass-spectrometry-example.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(1),[]),'selective-confirmatory-method-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(1),[]),na,eq,1).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(2),[]),'gas-chromatography-mass-spectrometry-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(2),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(3),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(2),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(4),[]),'liquid-chromatography-mass-spectrometry-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(4),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(5),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(5),[]),1,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(5),[]),2,'$guideline_id'(product,'cdc2022-opioid-rec10-imp13',3,ref(4),[])).
