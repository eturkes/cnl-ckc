% cdc2022-opioid-rec05-imp18.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec05-imp18',ace_sha256(d6dee376b24684988e86ac5310413f106b86700ca66d44a95a8d3d55308eeb85),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a clinician determines an ultimate-opioid-discontinuation-goal with a patient and the patient reaches a smallest-available-dose then the clinician can extend a dose-interval.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec05-imp18',1,box(1),[A,B,C,D,E,F]),can) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',1,box(1),[A,B,C,D,E,F]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',1,ref(7),[A,B,C,D,E,F]),'dose-interval',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',1,box(1),[A,B,C,D,E,F]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',1,ref(7),[A,B,C,D,E,F]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',1,box(1),[A,B,C,D,E,F]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',1,ref(8),[A,B,C,D,E,F]),extend) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',1,box(1),[A,B,C,D,E,F]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',1,ref(8),[A,B,C,D,E,F]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',1,box(1),[A,B,C,D,E,F]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',1,ref(8),[A,B,C,D,E,F]),2,'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',1,ref(7),[A,B,C,D,E,F])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E).
% S2: If a clinician determines an ultimate-opioid-discontinuation-goal with a patient and the patient reaches a smallest-available-dose and the patient uses an opioid at an interval of more than 1 day then the clinician can stop the opioid.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec05-imp18',2,box(1),[A,B,C,D,E,F,G,H,I,J]),can) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E), guideline_entity(actual,G,opioid,countable), guideline_cardinality(actual,G,na,eq,1), guideline_entity(actual,H,interval,countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,J,use), guideline_arg(actual,J,1,C), guideline_arg(actual,J,2,G), guideline_pp(actual,J,at,H), guideline_recurrence(actual,J,I,K), guideline_cardinality(actual,I,na,L,M), guideline_unit(actual,I,K), guideline_satisfies(L,M,K,greater,1,day).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',2,box(1),[A,B,C,D,E,F,G,H,I,J]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',2,ref(11),[A,B,C,D,E,F,G,H,I,J]),stop) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E), guideline_entity(actual,G,opioid,countable), guideline_cardinality(actual,G,na,eq,1), guideline_entity(actual,H,interval,countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,J,use), guideline_arg(actual,J,1,C), guideline_arg(actual,J,2,G), guideline_pp(actual,J,at,H), guideline_recurrence(actual,J,I,K), guideline_cardinality(actual,I,na,L,M), guideline_unit(actual,I,K), guideline_satisfies(L,M,K,greater,1,day).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',2,box(1),[A,B,C,D,E,F,G,H,I,J]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',2,ref(11),[A,B,C,D,E,F,G,H,I,J]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E), guideline_entity(actual,G,opioid,countable), guideline_cardinality(actual,G,na,eq,1), guideline_entity(actual,H,interval,countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,J,use), guideline_arg(actual,J,1,C), guideline_arg(actual,J,2,G), guideline_pp(actual,J,at,H), guideline_recurrence(actual,J,I,K), guideline_cardinality(actual,I,na,L,M), guideline_unit(actual,I,K), guideline_satisfies(L,M,K,greater,1,day).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec05-imp18',2,box(1),[A,B,C,D,E,F,G,H,I,J]),'$guideline_id'(product,'cdc2022-opioid-rec05-imp18',2,ref(11),[A,B,C,D,E,F,G,H,I,J]),2,G) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'ultimate-opioid-discontinuation-goal',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_event(actual,D,determine), guideline_arg(actual,D,1,A), guideline_arg(actual,D,2,B), guideline_pp(actual,D,with,C), guideline_entity(actual,E,'smallest-available-dose',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,reach), guideline_arg(actual,F,1,C), guideline_arg(actual,F,2,E), guideline_entity(actual,G,opioid,countable), guideline_cardinality(actual,G,na,eq,1), guideline_entity(actual,H,interval,countable), guideline_cardinality(actual,H,na,eq,1), guideline_event(actual,J,use), guideline_arg(actual,J,1,C), guideline_arg(actual,J,2,G), guideline_pp(actual,J,at,H), guideline_recurrence(actual,J,I,K), guideline_cardinality(actual,I,na,L,M), guideline_unit(actual,I,K), guideline_satisfies(L,M,K,greater,1,day).
