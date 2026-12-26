% cdc2022-opioid-s40-19.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s40-19',ace_sha256('416bb1fb305d5ab5fde2e06576d9d69eac8e8bf512411d6c44449f04edd0a5a8'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient has an injury-mechanism and the injury-mechanism likely results in a prolonged-severe-pain then a longer-opioid-therapy-duration shows a higher-need-likelihood for the patient.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(6),[A,B,C,D,E]),'longer-opioid-therapy-duration',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(6),[A,B,C,D,E]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(7),[A,B,C,D,E]),'higher-need-likelihood',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(7),[A,B,C,D,E]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(8),[A,B,C,D,E]),show) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(8),[A,B,C,D,E]),1,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(6),[A,B,C,D,E])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(8),[A,B,C,D,E]),2,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(7),[A,B,C,D,E])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_pp(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',1,ref(8),[A,B,C,D,E]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'injury-mechanism',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,'prolonged-severe-pain',countable), guideline_cardinality(actual,D,na,eq,1), guideline_event(actual,E,result), guideline_qualifier(actual,E,possibility,likely), guideline_arg(actual,E,1,B), guideline_pp(actual,E,in,D).
guideline_judgment('cdc2022-opioid-s40-19',1,likely).
% S2: A prolonged-severe-pain-mechanism-example is a severe-traumatic-injury-example.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(1),[]),'prolonged-severe-pain-mechanism-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(1),[]),na,eq,1).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(2),[]),'severe-traumatic-injury-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(2),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(3),[]),be).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-s40-19',2,ref(2),[])).
