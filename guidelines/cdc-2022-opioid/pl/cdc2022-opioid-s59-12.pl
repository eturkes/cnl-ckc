% cdc2022-opioid-s59-12.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s59-12',ace_sha256(bd1f9536813efaf6c16c1443871652294ca8136db6cbe900d1f0bec0e6a928c0),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every naltrexone-initiation-opioid-free-interval should last for at least 7 days to 10 days.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),should) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(2),[A]),day,countable) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(2),[A]),na,geq,7) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_unit('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(2),[A]),day) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(3),[A]),day,countable) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(3),[A]),na,eq,10) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_unit('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(3),[A]),day) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(4),[A]),last) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(4),[A]),1,A) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(4),[A]),to,'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(3),[A])) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_range('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(2),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(3),[A])) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(4),[A]),for,'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(2),[A])) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_interval('$guideline_id'(context,'cdc2022-opioid-s59-12',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(4),[A]),duration,'$guideline_id'(product,'cdc2022-opioid-s59-12',1,ref(2),[A]),day,none) :- guideline_entity(actual,A,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S2: If a patient does not provably have a naltrexone-initiation-opioid-free-interval and there is a clinician then it is recommended that the clinician does not administer a first-naltrexone-dose to the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(1),[A,B]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(1),[A,B]),'$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),-) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_extent('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),6) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(5),[A,B]),'first-naltrexone-dose',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(5),[A,B]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(6),[A,B]),administer) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(6),[A,B]),1,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(6),[A,B]),2,'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(5),[A,B])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s59-12',2,box(2),[A,B]),'$guideline_id'(product,'cdc2022-opioid-s59-12',2,ref(6),[A,B]),to,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), \+ (guideline_entity(actual,C,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,have), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,C)), guideline_entity(actual,B,clinician,countable), guideline_cardinality(actual,B,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S3: If a patient has a naltrexone-initiation-opioid-free-interval then every clinician may administer a first-naltrexone-dose to the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),may) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(5),[A,B,C,D]),'first-naltrexone-dose',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(5),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(6),[A,B,C,D]),administer) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(6),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(6),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(5),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s59-12',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s59-12',3,ref(6),[A,B,C,D]),to,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naltrexone-initiation-opioid-free-interval',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
