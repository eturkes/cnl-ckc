% cdc2022-opioid-s29-08.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s29-08',ace_sha256('50aa5c06b95d8f28cb0378baeb2a0248618fdf4240581a6ee14f978ab00f9f48'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient regularly takes an opioid then the patient can usually need a prophylactic-pharmacologic-bowel-therapy for a regular-bowel-movement.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),can) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(4),[A,B,C]),'prophylactic-pharmacologic-bowel-therapy',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(4),[A,B,C]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(5),[A,B,C]),'regular-bowel-movement',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(5),[A,B,C]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_qualifier('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(6),[A,B,C]),usuality,usually) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_event('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(6),[A,B,C]),need) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(6),[A,B,C]),1,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(6),[A,B,C]),2,'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(4),[A,B,C])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s29-08',1,box(1),[A,B,C]),'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(6),[A,B,C]),for,'$guideline_id'(product,'cdc2022-opioid-s29-08',1,ref(5),[A,B,C])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,opioid,countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,take), guideline_qualifier(actual,C,usuality,regularly), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B).
% S2: A prophylactic-pharmacologic-bowel-therapy-example includes a senna-stimulant-laxative-example and includes a senna-with-stool-softener-example.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(1),[]),'prophylactic-pharmacologic-bowel-therapy-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(1),[]),na,eq,1).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(2),[]),'senna-stimulant-laxative-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(2),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(3),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(2),[])).
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(4),[]),'senna-with-stool-softener-example',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(4),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(5),[]),include).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(5),[]),1,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(5),[]),2,'$guideline_id'(product,'cdc2022-opioid-s29-08',2,ref(4),[])).
