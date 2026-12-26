% cdc2022-opioid-s30-05.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s30-05',ace_sha256(d06cd64cd75d4a15f135074281ec278e33a3a73081c9180b496f928b4d80fbb0),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a medication is needed then every clinician should ideally combine the medication with a nonpharmacologic-therapy.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),should) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(5),[A,B,C,D]),'nonpharmacologic-therapy',countable) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(5),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(6),[A,B,C,D]),ideality,ideally) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(6),[A,B,C,D]),combine) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(6),[A,B,C,D]),1,D) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(6),[A,B,C,D]),2,A) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s30-05',1,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(6),[A,B,C,D]),with,'$guideline_id'(product,'cdc2022-opioid-s30-05',1,ref(5),[A,B,C,D])) :- guideline_entity(actual,A,medication,countable), guideline_cardinality(actual,A,na,eq,1), guideline_event(actual,C,be), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_property(actual,B,needed,pos), guideline_qualifier(actual,C,applicability,needed), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_judgment('cdc2022-opioid-s30-05',1,needed).
% S2: Every medication-nonpharmacologic-therapy-combination can improve a pain and can improve a patient-function.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(1),[A]),can) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(2),[A]),pain,countable) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(3),[A]),improve) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(3),[A]),1,A) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(2),[A])) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(2),[A]),can) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(4),[A]),'patient-function',countable) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(4),[A]),na,eq,1) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(5),[A]),improve) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(5),[A]),1,A) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-05',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(5),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s30-05',2,ref(4),[A])) :- guideline_entity(actual,A,'medication-nonpharmacologic-therapy-combination',countable), guideline_cardinality(actual,A,na,eq,1).
