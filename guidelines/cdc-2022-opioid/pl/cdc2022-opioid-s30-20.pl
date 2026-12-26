% cdc2022-opioid-s30-20.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s30-20',ace_sha256('3f851de8864e6f2802a999ad78812aea09dbb63cf0cf66c5447497c2a0bce6f9'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every medication-combination can sometimes provide a complementary-or-synergistic-benefit.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),can) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(2),[A]),'complementary-or-synergistic-benefit',countable) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(3),[A]),usuality,sometimes) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(3),[A]),provide) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(3),[A]),1,A) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-20',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s30-20',1,ref(2),[A])) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
% S2: Every medication-combination can sometimes facilitate a lower-individual-medication-dosing.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),can) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(2),[A]),'lower-individual-medication-dosing',countable) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(3),[A]),usuality,sometimes) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(3),[A]),facilitate) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(3),[A]),1,A) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s30-20',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s30-20',2,ref(2),[A])) :- guideline_entity(actual,A,'medication-combination',countable), guideline_cardinality(actual,A,na,eq,1).
% S3: Every cited-neuropathic-pain-trial demonstrates a complementary-or-synergistic-medication-combination-benefit.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s30-20',3,ref(2),[A]),'complementary-or-synergistic-medication-combination-benefit',countable) :- guideline_entity(actual,A,'cited-neuropathic-pain-trial',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s30-20',3,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'cited-neuropathic-pain-trial',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s30-20',3,ref(3),[A]),demonstrate) :- guideline_entity(actual,A,'cited-neuropathic-pain-trial',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s30-20',3,ref(3),[A]),1,A) :- guideline_entity(actual,A,'cited-neuropathic-pain-trial',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s30-20',3,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s30-20',3,ref(2),[A])) :- guideline_entity(actual,A,'cited-neuropathic-pain-trial',countable), guideline_cardinality(actual,A,na,eq,1).
