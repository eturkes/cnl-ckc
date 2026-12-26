% cdc2022-opioid-rec09-imp07.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec09-imp07',ace_sha256('15fff7152dc836b03ad0c26208b13a5989302c572b1acb7743c645caebefc3d2'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every PDMP-generated-risk-score is not a validated-clinical-outcome-predictor.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),-) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_extent('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),5) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',1,ref(2),[A]),'validated-clinical-outcome-predictor',countable) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',1,ref(3),[A]),be) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',1,ref(3),[A]),1,A) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',1,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',1,ref(2),[A])) :- guideline_entity(actual,A,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,A,na,eq,1).
% S2: If a clinician considers a PDMP-generated-risk-score then it is recommended that the clinician does not use the PDMP-generated-risk-score as a clinical-judgment-replacement.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(1),[A,B,C]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(1),[A,B,C]),'$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),-) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_extent('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),6) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(4),[A,B,C]),'clinical-judgment-replacement',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(4),[A,B,C]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(5),[A,B,C]),use) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(5),[A,B,C]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(5),[A,B,C]),2,B) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec09-imp07',2,box(2),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(5),[A,B,C]),as,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',2,ref(4),[A,B,C])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'PDMP-generated-risk-score',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,consider), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ guideline_exclusion('cdc-2022-opioid').
% S3: A clinical-outcome-example is an overdose-example.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(1),[]),'clinical-outcome-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(1),[]),na,eq,1).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(2),[]),'overdose-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(2),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(3),[]),be).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-rec09-imp07',3,ref(2),[])).
