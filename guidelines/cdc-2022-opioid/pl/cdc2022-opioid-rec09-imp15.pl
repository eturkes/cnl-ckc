% cdc2022-opioid-rec09-imp15.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec09-imp15',ace_sha256('4e22eb5688bbd6428c4fa02324e407233d157e28973c73a439f5c35d46993684'),ulex(sha256('2aa163655f79620ce0e7a06a37791288e8a6f59bf2cbe43969a043e59dbbc0d9')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient receives at least 2 concurrent-opioid-prescriptions then every clinician should consider a combined-opioid-dosage for the patient during an MME-dosage-determination and should assess an overdose-risk for the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(5),[A,B,C,D]),'combined-opioid-dosage',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(5),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(6),[A,B,C,D]),'MME-dosage-determination',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(6),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(7),[A,B,C,D]),consider) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(7),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(7),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(5),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(7),[A,B,C,D]),during,'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(6),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(7),[A,B,C,D]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(8),[A,B,C,D]),'overdose-risk',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(8),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(9),[A,B,C,D]),assess) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(9),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(9),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(8),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec09-imp15',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp15',1,ref(9),[A,B,C,D]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'concurrent-opioid-prescription',countable), guideline_cardinality(actual,B,na,E,F), guideline_satisfies(E,F,geq,2), guideline_event(actual,C,receive), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
