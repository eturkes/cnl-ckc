% cdc2022-opioid-s51-19.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s51-19',ace_sha256('43ac0b6d991db4043ab0f2092b5857380c9c740157d2f5ce1423c7c4fb18dd04'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: There is a PDMP-information-based-patient-dismissal-report.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s51-19',1,ref(1),[]),'PDMP-information-based-patient-dismissal-report',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s51-19',1,ref(1),[]),na,eq,1).
% S2: If a clinician dismisses a patient from a clinician-practice on a PDMP-information-basis then the clinician can possibly affect a patient-safety adversely and can possibly cause an untreated-or-undertreated-pain.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),can) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(6),[A,B,C,D,E]),'patient-safety',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(6),[A,B,C,D,E]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(7),[A,B,C,D,E]),possibility,possibly) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(7),[A,B,C,D,E]),affect) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(7),[A,B,C,D,E]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(7),[A,B,C,D,E]),2,'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(6),[A,B,C,D,E])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(1),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(7),[A,B,C,D,E]),manner,adversely) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),can) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(8),[A,B,C,D,E]),'untreated-or-undertreated-pain',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(8),[A,B,C,D,E]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(9),[A,B,C,D,E]),possibility,possibly) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(9),[A,B,C,D,E]),cause) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(9),[A,B,C,D,E]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s51-19',2,box(2),[A,B,C,D,E]),'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(9),[A,B,C,D,E]),2,'$guideline_id'(product,'cdc2022-opioid-s51-19',2,ref(8),[A,B,C,D,E])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,patient,countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,'clinician-practice',countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'PDMP-information-basis',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,dismiss), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,on,D), guideline_pp(actual,E,from,C).
