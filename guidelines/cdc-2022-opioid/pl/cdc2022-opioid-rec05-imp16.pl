% cdc2022-opioid-rec05-imp16.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec05-imp16',ace_sha256(dbcf3e746b3dc4e9438bcbe0b14e0e9c7b2e323092056014e3cb12f04aa03cff),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every clinician should carefully assess a dosage-increase-benefit with a patient before a taper-reversal and should carefully assess a dosage-increase-risk with a patient before a taper-reversal.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(2),[A]),'dosage-increase-benefit',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(3),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(4),[A]),'taper-reversal',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(4),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),manner,carefully) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),assess) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(4),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_order('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(4),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(5),[A]),with,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(6),[A]),'dosage-increase-risk',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(6),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(7),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(7),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(8),[A]),'taper-reversal',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(8),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),manner,carefully) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),assess) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(6),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(8),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_order('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(8),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',1,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(9),[A]),with,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',1,ref(7),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S2: Every clinician should carefully discuss a dosage-increase-benefit with a patient before a taper-reversal and should carefully discuss a dosage-increase-risk with a patient before a taper-reversal.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(2),[A]),'dosage-increase-benefit',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(3),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(4),[A]),'taper-reversal',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(4),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),manner,carefully) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),discuss) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(4),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_order('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(4),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(5),[A]),with,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(6),[A]),'dosage-increase-risk',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(6),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(7),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(7),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(8),[A]),'taper-reversal',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(8),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),manner,carefully) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),discuss) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(6),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(8),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_order('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),before,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(8),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec05-imp16',2,box(2),[A]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(9),[A]),with,'$guideline_id'(product,'cdc2022-opioid-rec05-imp16',2,ref(7),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
