% cdc2022-opioid-s23-06.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s23-06',ace_sha256(a47797cb41f54bffb6a9844397c99b8456e40079d03f2254a9a255eec85c940a),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: If a patient uses a stool-softener and the patient does not provably use an additional-laxative and there is a clinician then it is recommended that the clinician does not use the stool-softener for the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(1),[A,B,C,D]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator('$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(1),[A,B,C,D]),'$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(2),[A,B,C,D]),-) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_extent('$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(2),[A,B,C,D]),4) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',1,ref(7),[A,B,C,D]),use) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',1,ref(7),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',1,ref(7),[A,B,C,D]),2,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s23-06',1,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',1,ref(7),[A,B,C,D]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'stool-softener',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S2: If a patient uses a fiber-laxative and the patient does not provably use an additional-laxative and there is a clinician then it is recommended that the clinician does not use the fiber-laxative for the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(1),[A,B,C,D]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_operator('$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(1),[A,B,C,D]),'$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(2),[A,B,C,D]),-) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_extent('$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(2),[A,B,C,D]),4) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',2,ref(7),[A,B,C,D]),use) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',2,ref(7),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',2,ref(7),[A,B,C,D]),2,B) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s23-06',2,box(2),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-s23-06',2,ref(7),[A,B,C,D]),for,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'fiber-laxative',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,use), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), \+ (guideline_entity(actual,E,'additional-laxative',countable), guideline_cardinality(actual,E,na,eq,1), guideline_event(actual,F,use), guideline_arg(actual,F,1,A), guideline_arg(actual,F,2,E)), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
