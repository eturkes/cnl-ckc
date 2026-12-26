% cdc2022-opioid-s37-19.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s37-19',ace_sha256('6f1f1c4a07ad49a73b5eeefe7f13f87084be4d66d04507e7d83ca4c14a529963'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient does not have an imminent-opioid-regimen-harm-risk and there is a clinician then it is false that the clinician should immediately taper an opioid for the patient, and the clinician may reach a taper-agreement with the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(2),[A,B]),-) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_extent('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(2),[A,B]),1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(2),[A,B]),'$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_extent('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),7) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(5),[A,B]),opioid,countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(5),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(6),[A,B]),manner,immediately) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(6),[A,B]),taper) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(6),[A,B]),1,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(6),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(5),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(3),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(6),[A,B]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),may) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(7),[A,B]),'taper-agreement',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(7),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(8),[A,B]),reach) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(8),[A,B]),1,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(8),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(7),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s37-19',1,box(4),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s37-19',1,ref(8),[A,B]),with,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(C,D,'imminent-opioid-regimen-harm-risk',countable), guideline_operator(actual,C,-), guideline_extent(C,5), guideline_cardinality(C,D,na,eq,1), guideline_event(C,E,have), guideline_arg(C,E,1,A), guideline_arg(C,E,2,D), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_judgment('cdc2022-opioid-s37-19',1,'imminent-opioid-regimen-harm-risk').
% S2: An imminent-opioid-regimen-harm-risk-example includes an imminent-overdose-risk-example and includes an imminent-other-injury-risk-example.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(1),[]),'imminent-opioid-regimen-harm-risk-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(1),[]),na,eq,1).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(2),[]),'imminent-overdose-risk-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(2),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(3),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(2),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(4),[]),'imminent-other-injury-risk-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(4),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(5),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(5),[]),1,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(5),[]),2,'$guideline_id'(product,'cdc2022-opioid-s37-19',2,ref(4),[])).
