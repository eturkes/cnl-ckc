% cdc2022-opioid-s28-24.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s28-24',ace_sha256('10c33f1e9a30fde44878bb9082175d19822e28a9f8407f2a98b48b741c8f36dc'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every guideline-clinical-evidence-review lacks a written-agreement-or-treatment-plan-effectiveness-study.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',1,ref(2),[A]),'written-agreement-or-treatment-plan-effectiveness-study',countable) :- guideline_entity(actual,A,'guideline-clinical-evidence-review',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'guideline-clinical-evidence-review',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',1,ref(3),[A]),lack) :- guideline_entity(actual,A,'guideline-clinical-evidence-review',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',1,ref(3),[A]),1,A) :- guideline_entity(actual,A,'guideline-clinical-evidence-review',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',1,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s28-24',1,ref(2),[A])) :- guideline_entity(actual,A,'guideline-clinical-evidence-review',countable), guideline_cardinality(actual,A,na,eq,1).
% S2: If a clinician clearly documents a treatment-plan with a patient before an opioid-prescribing and the treatment-plan includes a specific-functional-goal then the clinician clarifies an opioid-prescribing-and-monitoring-expectation with the patient for a patient-safety-health-and-well-being-improvement.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(8),[A,B,C,D,E,F,G]),'opioid-prescribing-and-monitoring-expectation',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(8),[A,B,C,D,E,F,G]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(9),[A,B,C,D,E,F,G]),'patient-safety-health-and-well-being-improvement',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(9),[A,B,C,D,E,F,G]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(10),[A,B,C,D,E,F,G]),clarify) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(10),[A,B,C,D,E,F,G]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(10),[A,B,C,D,E,F,G]),2,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(8),[A,B,C,D,E,F,G])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_pp(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(10),[A,B,C,D,E,F,G]),for,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(9),[A,B,C,D,E,F,G])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
guideline_pp(actual,'$guideline_id'(product,'cdc2022-opioid-s28-24',2,ref(10),[A,B,C,D,E,F,G]),with,C) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'treatment-plan',countable), guideline_cardinality(actual,B,na,eq,1), guideline_entity(actual,C,patient,countable), guideline_cardinality(actual,C,na,eq,1), guideline_entity(actual,D,'opioid-prescribing',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,document), guideline_qualifier(actual,E,manner,clearly), guideline_arg(actual,E,1,A), guideline_arg(actual,E,2,B), guideline_pp(actual,E,before,D), guideline_order(actual,E,before,D), guideline_pp(actual,E,with,C), guideline_entity(actual,F,'specific-functional-goal',countable), guideline_cardinality(actual,F,na,eq,1), guideline_event(actual,G,include), guideline_arg(actual,G,1,B), guideline_arg(actual,G,2,F).
