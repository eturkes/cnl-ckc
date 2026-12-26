% cdc2022-opioid-rec06-imp14.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec06-imp14',ace_sha256('8eb1034728100b2201c7103003388bb72ee431cef458252418da022d7651408a'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient has an initial-opioid-prescription and the initial-opioid-prescription has a duration and the patient needs a taper and the taper has a taper-duration then the taper-duration can possibly need an adjustment for the duration.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),can) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(10),[A,B,C,D,E,F,G,H,I]),adjustment,countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(10),[A,B,C,D,E,F,G,H,I]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(11),[A,B,C,D,E,F,G,H,I]),possibility,possibly) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(11),[A,B,C,D,E,F,G,H,I]),need) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(11),[A,B,C,D,E,F,G,H,I]),1,H) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(11),[A,B,C,D,E,F,G,H,I]),2,'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(10),[A,B,C,D,E,F,G,H,I])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec06-imp14',1,box(1),[A,B,C,D,E,F,G,H,I]),'$guideline_id'(product,'cdc2022-opioid-rec06-imp14',1,ref(11),[A,B,C,D,E,F,G,H,I]),for,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'initial-opioid-prescription',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,duration,countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,have), guideline_arg(actual,E,1,B), guideline_arg(actual,E,2,D), guideline_entity(actual,F,taper,countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,need), guideline_arg(actual,G,1,A), guideline_arg(actual,G,2,F), guideline_entity(actual,H,'taper-duration',countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,I,have), guideline_arg(actual,I,1,F), guideline_arg(actual,I,2,H).
guideline_judgment('cdc2022-opioid-rec06-imp14',1,need).
