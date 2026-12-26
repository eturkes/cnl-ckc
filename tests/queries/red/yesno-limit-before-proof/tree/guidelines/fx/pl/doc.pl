% doc.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.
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
guideline_document(doc,ace_sha256(f2cbd2e45cf351ebdc1c338853a7d245488c07c9153399f9bfccfe476b65d5df),ulex(none),vocabulary(none)).
% S1: Synthetic attributed fixture sentence.
guideline_entity(actual,'$guideline_id'(product,doc,1,ref(1),[]),patient,countable) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(0),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(0),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(1),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(0),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(1),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(1),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(2),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(1),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(2),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(2),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(3),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(2),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(3),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(3),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(4),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(3),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(4),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(4),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(5),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(4),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(5),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(5),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(6),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(5),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(6),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(6),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(7),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(6),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(7),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(7),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(8),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(7),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(8),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(8),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(9),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(8),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(9),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(9),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(10),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(9),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(10),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(10),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(11),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(10),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(11),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(11),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(12),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(11),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(12),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(12),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(13),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(12),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(13),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(13),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(14),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(13),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(14),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(14),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(15),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(14),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(15),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(15),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(16),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(15),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(16),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(16),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(17),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(16),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(17),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(17),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(18),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(17),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(18),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(18),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(19),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(18),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(19),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(19),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(20),pos).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(19),pos) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(1),[]),branch(20),pos).
guideline_entity(actual,'$guideline_id'(product,doc,1,ref(1),[]),patient,countable).
guideline_cardinality(actual,'$guideline_id'(product,doc,1,ref(1),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,doc,1,ref(2),[]),wait).
guideline_arg(actual,'$guideline_id'(product,doc,1,ref(2),[]),1,'$guideline_id'(product,doc,1,ref(1),[])).
