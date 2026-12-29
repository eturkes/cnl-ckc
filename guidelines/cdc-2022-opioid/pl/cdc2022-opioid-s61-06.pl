% cdc2022-opioid-s61-06.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s61-06',ace_sha256(c0345d7b3181a5df9c035f1c782480a7214fbf024f88cb5df8d859ab92d4f384),ulex(sha256('2aa163655f79620ce0e7a06a37791288e8a6f59bf2cbe43969a043e59dbbc0d9')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If there is a patient then every clinician should jointly identify a treatment-goal with the patient and should jointly identify a functional-goal with the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(3),[A,B]),'treatment-goal',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(3),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(4),[A,B]),manner,jointly) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(4),[A,B]),identify) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(4),[A,B]),1,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(4),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(3),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(4),[A,B]),with,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(5),[A,B]),'functional-goal',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(5),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(6),[A,B]),manner,jointly) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(6),[A,B]),identify) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(6),[A,B]),1,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(6),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(5),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s61-06',1,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',1,ref(6),[A,B]),with,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S2: If there is a patient and there is a clinician then it is recommended that the clinician jointly tailors a treatment-approach with the patient and that the treatment-approach considers an available-treatment-option-benefit and considers an available-treatment-option-risk.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(3),[A,B]),'treatment-approach',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(3),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(4),[A,B]),manner,jointly) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(4),[A,B]),tailor) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(4),[A,B]),1,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(4),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(3),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(4),[A,B]),with,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(5),[A,B]),'available-treatment-option-benefit',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(5),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(6),[A,B]),consider) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(6),[A,B]),1,'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(3),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(6),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(5),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(7),[A,B]),'available-treatment-option-risk',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(7),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(8),[A,B]),consider) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(8),[A,B]),1,'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(3),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s61-06',2,box(1),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(8),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s61-06',2,ref(7),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
