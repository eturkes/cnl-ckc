% cdc2022-opioid-s18-06.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-s18-06',ace_sha256(ce7bef5f0494748e2e3e73f9e50949557022dac69936dcd9365578b54034e1cf),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: A multimodal-and-multidisciplinary-pain-management-approach is critical.
guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(1),[]),'multimodal-and-multidisciplinary-pain-management-approach',countable).
guideline_cardinality(actual,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(1),[]),na,eq,1).
guideline_property(actual,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(2),[]),critical,pos).
guideline_event(actual,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(3),[]),be).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(3),[]),1,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(1),[])).
guideline_arg(actual,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(3),[]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',1,ref(2),[])).
% S2: Every clinician should use a multimodal-and-multidisciplinary-pain-management-approach.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s18-06',2,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',2,ref(2),[A]),'multimodal-and-multidisciplinary-pain-management-approach',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',2,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s18-06',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',2,ref(3),[A]),use) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',2,ref(3),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',2,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',2,ref(3),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',2,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S3: Every clinician should consider a physical-health during a multimodal-and-multidisciplinary-pain-management-approach.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(2),[A]),'physical-health',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(3),[A]),'multimodal-and-multidisciplinary-pain-management-approach',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(4),[A]),consider) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s18-06',3,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(4),[A]),during,'$guideline_id'(product,'cdc2022-opioid-s18-06',3,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S4: Every clinician should consider a behavioral-health during a multimodal-and-multidisciplinary-pain-management-approach.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(2),[A]),'behavioral-health',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(3),[A]),'multimodal-and-multidisciplinary-pain-management-approach',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(4),[A]),consider) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s18-06',4,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(4),[A]),during,'$guideline_id'(product,'cdc2022-opioid-s18-06',4,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S5: Every clinician should consider a long-term-services-and-supports during a multimodal-and-multidisciplinary-pain-management-approach.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(2),[A]),'long-term-services-and-supports',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(3),[A]),'multimodal-and-multidisciplinary-pain-management-approach',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(4),[A]),consider) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s18-06',5,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(4),[A]),during,'$guideline_id'(product,'cdc2022-opioid-s18-06',5,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S6: Every clinician should consider an expected-health-outcome during a multimodal-and-multidisciplinary-pain-management-approach.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(2),[A]),'expected-health-outcome',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(3),[A]),'multimodal-and-multidisciplinary-pain-management-approach',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(4),[A]),consider) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s18-06',6,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(4),[A]),during,'$guideline_id'(product,'cdc2022-opioid-s18-06',6,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S7: Every clinician should consider a well-being during a multimodal-and-multidisciplinary-pain-management-approach.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(2),[A]),'well-being',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(3),[A]),'multimodal-and-multidisciplinary-pain-management-approach',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(4),[A]),consider) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_pp('$guideline_id'(context,'cdc2022-opioid-s18-06',7,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(4),[A]),during,'$guideline_id'(product,'cdc2022-opioid-s18-06',7,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
