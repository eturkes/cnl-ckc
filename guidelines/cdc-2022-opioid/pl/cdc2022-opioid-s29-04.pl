% cdc2022-opioid-s29-04.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s29-04',ace_sha256(de2e6b8b61fcbe8927c3becd7ee7366b34586787a9e6882ba81e800c20d33847),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every clinician should emphasize a function-improvement-primary-goal with a patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(2),[A]),'function-improvement-primary-goal',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(3),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(4),[A]),emphasize) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s29-04',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(4),[A]),with,'$guideline_id'(product,'cdc2022-opioid-s29-04',1,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S2: Every clinician should explain a function-improvement-possibility-without-pain-elimination with a patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(2),[A]),'function-improvement-possibility-without-pain-elimination',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(3),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(4),[A]),explain) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s29-04',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(4),[A]),with,'$guideline_id'(product,'cdc2022-opioid-s29-04',2,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S3: If a patient has a pain and the pain persists then it is possible that the patient experiences a function-improvement.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s29-04',3,box(1),[A,B,C,D]),can) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,pain,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_event(actual,D,persist), guideline_arg(actual,D,1,B).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-04',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s29-04',3,ref(5),[A,B,C,D]),'function-improvement',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,pain,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_event(actual,D,persist), guideline_arg(actual,D,1,B).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-04',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s29-04',3,ref(5),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,pain,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_event(actual,D,persist), guideline_arg(actual,D,1,B).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s29-04',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s29-04',3,ref(6),[A,B,C,D]),experience) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,pain,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_event(actual,D,persist), guideline_arg(actual,D,1,B).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-04',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s29-04',3,ref(6),[A,B,C,D]),1,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,pain,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_event(actual,D,persist), guideline_arg(actual,D,1,B).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-04',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s29-04',3,ref(6),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-s29-04',3,ref(5),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,pain,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_event(actual,D,persist), guideline_arg(actual,D,1,B).
