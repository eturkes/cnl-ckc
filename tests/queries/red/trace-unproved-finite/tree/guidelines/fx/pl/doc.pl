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
guideline_entity(actual,'$guideline_id'(product,doc,1,ref(1),[]),patient,countable) :- \+ guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n0,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n0,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n1,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n1,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n2,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n2,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n3,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n3,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n4,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n4,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n5,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n5,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n6,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n6,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n7,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n7,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n8,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n8,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n9,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n9,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n10,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n10,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n11,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n11,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n12,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n12,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n13,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n13,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n14,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n14,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n15,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n15,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n16,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n16,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n17,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n17,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n18,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n18,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n19,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n19,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n20,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n20,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n21,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n21,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n22,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n22,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n23,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n23,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n24,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n24,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n25,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n25,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n26,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n26,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n27,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n27,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n28,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n28,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n29,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n29,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n30,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n30,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n31,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n31,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n32,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n32,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n33,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n33,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n34,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n34,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n35,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n35,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n36,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n36,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n37,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n37,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n38,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n38,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n39,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n39,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n40,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n40,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n41,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n41,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n42,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n42,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n43,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n43,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n44,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n44,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n45,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n45,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n46,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n46,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n47,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n47,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n48,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n48,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n49,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n49,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n50,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n50,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n51,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n51,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n52,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n52,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n53,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n53,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n54,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n54,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n55,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n55,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n56,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n56,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n57,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n57,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n58,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n58,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n59,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n59,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n60,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n60,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n61,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n61,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n62,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n62,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n63,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n63,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n64,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n64,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n65,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n65,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n66,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n66,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n67,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n67,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n68,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n68,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n69,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n69,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n70,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n70,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n71,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n71,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n72,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n72,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n73,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n73,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n74,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n74,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n75,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n75,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n76,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n76,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n77,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n77,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n78,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n78,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n79,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n79,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n80,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n80,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n81,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n81,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n82,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n82,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n83,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n83,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n84,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n84,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n85,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n85,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n86,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n86,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n87,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n87,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n88,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n88,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n89,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n89,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n90,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n90,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n91,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n91,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n92,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n92,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n93,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n93,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n94,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n94,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n95,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n95,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n96,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n96,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n97,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n97,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n98,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n98,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n99,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n99,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n100,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n100,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n101,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n101,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n102,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n102,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n103,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n103,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n104,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n104,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n105,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n105,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n106,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n106,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n107,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n107,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n108,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n108,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n109,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n109,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n110,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n110,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n111,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n111,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n112,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n112,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n113,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n113,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n114,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n114,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n115,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n115,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n116,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n116,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n117,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n117,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n118,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n118,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n119,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n119,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n120,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n120,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n121,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n121,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n122,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n122,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n123,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n123,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n124,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n124,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n125,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n125,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n126,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n126,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n127,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n127,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n128,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n128,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n129,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n129,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n130,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n130,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n131,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n131,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n132,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n132,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n133,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n133,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n134,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n134,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n135,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n135,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n136,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n136,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n137,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n137,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n138,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n138,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n139,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n139,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n140,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n140,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n141,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n141,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n142,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n142,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n143,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n143,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n144,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n144,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n145,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n145,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n146,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n146,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n147,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n147,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n148,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n148,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n149,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n149,deep,countable) :- guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n150,deep,countable).
guideline_entity('$guideline_id'(product,doc,1,ref(1),[]),n150,deep,countable).
guideline_cardinality(actual,'$guideline_id'(product,doc,1,ref(1),[]),na,eq,1).
guideline_event(actual,'$guideline_id'(product,doc,1,ref(2),[]),wait).
guideline_arg(actual,'$guideline_id'(product,doc,1,ref(2),[]),1,'$guideline_id'(product,doc,1,ref(1),[])).
