% cdc2022-opioid-rec08-imp06.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document('cdc2022-opioid-rec08-imp06',ace_sha256('433ca18869fa40d7834bcf0e8d10ce62468eb7e67133df7bcfb25951d27ceb02'),ulex(sha256('85ebd7525d3a0aec1a38c94669de17cfba42a03fdb2c53cc86264cfbf0b87d7e')),vocabulary(sha256('3715d853eb500bb87fd1a0373702ddfed3f7f3b899385106b5aff0425d810b72'))).
% S1: Every clinician should offer a naloxone-dose to a patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),should) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(2),[A]),'naloxone-dose',countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(2),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(3),[A]),patient,countable) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(3),[A]),na,eq,1) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(4),[A]),offer) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(4),[A]),1,A) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(4),[A]),2,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(2),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',1,box(1),[A]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(4),[A]),3,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',1,ref(3),[A])) :- guideline_entity(actual,A,clinician,countable), guideline_cardinality(actual,A,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S2: If a patient has a naloxone-cost-barrier then every clinician should offer a naloxone-dose to the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(5),[A,B,C,D]),'naloxone-dose',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(5),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(6),[A,B,C,D]),offer) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(6),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(6),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(5),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',2,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',2,ref(6),[A,B,C,D]),3,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-cost-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S3: If a patient has a naloxone-access-barrier then every clinician should offer a naloxone-dose to the patient.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),should) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(5),[A,B,C,D]),'naloxone-dose',countable) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(5),[A,B,C,D]),na,eq,1) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(6),[A,B,C,D]),offer) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(6),[A,B,C,D]),1,D) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(6),[A,B,C,D]),2,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(5),[A,B,C,D])) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',3,box(1),[A,B,C,D]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',3,ref(6),[A,B,C,D]),3,A) :- guideline_entity(actual,A,patient,countable), guideline_cardinality(actual,A,na,eq,1), guideline_entity(actual,B,'naloxone-access-barrier',countable), guideline_cardinality(actual,B,na,eq,1), guideline_event(actual,C,have), guideline_arg(actual,C,1,A), guideline_arg(actual,C,2,B), guideline_entity(actual,D,clinician,countable), guideline_cardinality(actual,D,na,eq,1), \+ guideline_exclusion('cdc-2022-opioid').
% S4: It is possible that a naloxone-purchase is required before an opioid-prescription-filling.
guideline_operator(actual,'$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),can).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(1),[]),'naloxone-purchase',countable).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(1),[]),na,eq,1).
guideline_entity('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(2),[]),'opioid-prescription-filling',countable).
guideline_cardinality('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(2),[]),na,eq,1).
guideline_property('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(3),[]),required,pos).
guideline_event('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(4),[]),be).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(4),[]),1,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(1),[])).
guideline_arg('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(4),[]),2,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(3),[])).
guideline_pp('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(4),[]),before,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(2),[])).
guideline_order('$guideline_id'(context,'cdc2022-opioid-rec08-imp06',4,box(1),[]),'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(4),[]),before,'$guideline_id'(product,'cdc2022-opioid-rec08-imp06',4,ref(2),[])).
