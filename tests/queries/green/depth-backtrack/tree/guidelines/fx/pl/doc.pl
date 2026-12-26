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
guideline_document(doc,ace_sha256('8647489d63cfcde8184eb52d11768ae0aeed396bf4c03d5e4ef108d354040ca7'),ulex(none),vocabulary(none)).
% S1: Synthetic attributed fixture sentence.
guideline_entity(actual,'$guideline_id'(product,doc,1,ref(1),[]),patient,countable) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(10),[]),chain,positive).
guideline_entity(actual,'$guideline_id'(product,doc,1,ref(1),[]),patient,countable).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(10),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(11),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(11),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(12),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(12),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(13),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(13),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(14),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(14),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(15),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(15),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(16),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(16),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(17),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(17),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(18),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(18),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(19),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(19),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(20),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(20),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(21),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(21),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(22),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(22),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(23),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(23),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(24),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(24),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(25),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(25),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(26),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(26),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(27),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(27),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(28),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(28),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(29),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(29),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(30),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(30),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(31),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(31),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(32),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(32),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(33),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(33),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(34),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(34),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(35),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(35),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(36),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(36),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(37),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(37),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(38),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(38),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(39),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(39),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(40),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(40),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(41),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(41),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(42),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(42),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(43),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(43),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(44),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(44),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(45),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(45),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(46),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(46),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(47),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(47),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(48),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(48),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(49),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(49),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(50),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(50),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(51),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(51),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(52),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(52),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(53),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(53),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(54),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(54),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(55),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(55),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(56),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(56),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(57),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(57),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(58),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(58),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(59),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(59),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(60),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(60),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(61),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(61),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(62),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(62),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(63),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(63),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(64),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(64),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(65),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(65),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(66),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(66),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(67),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(67),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(68),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(68),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(69),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(69),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(70),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(70),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(71),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(71),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(72),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(72),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(73),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(73),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(74),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(74),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(75),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(75),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(76),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(76),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(77),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(77),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(78),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(78),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(79),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(79),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(80),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(80),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(81),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(81),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(82),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(82),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(83),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(83),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(84),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(84),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(85),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(85),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(86),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(86),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(87),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(87),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(88),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(88),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(89),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(89),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(90),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(90),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(91),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(91),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(92),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(92),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(93),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(93),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(94),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(94),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(95),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(95),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(96),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(96),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(97),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(97),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(98),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(98),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(99),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(99),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(100),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(100),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(101),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(101),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(102),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(102),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(103),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(103),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(104),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(104),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(105),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(105),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(106),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(106),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(107),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(107),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(108),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(108),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(109),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(109),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(110),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(110),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(111),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(111),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(112),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(112),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(113),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(113),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(114),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(114),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(115),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(115),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(116),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(116),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(117),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(117),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(118),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(118),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(119),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(119),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(120),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(120),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(121),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(121),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(122),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(122),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(123),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(123),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(124),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(124),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(125),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(125),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(126),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(126),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(127),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(127),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(128),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(128),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(129),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(129),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(130),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(130),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(131),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(131),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(132),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(132),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(133),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(133),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(134),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(134),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(135),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(135),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(136),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(136),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(137),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(137),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(138),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(138),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(139),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(139),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(140),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(140),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(141),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(141),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(142),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(142),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(143),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(143),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(144),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(144),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(145),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(145),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(146),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(146),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(147),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(147),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(148),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(148),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(149),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(149),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(150),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(150),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(151),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(151),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(152),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(152),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(153),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(153),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(154),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(154),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(155),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(155),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(156),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(156),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(157),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(157),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(158),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(158),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(159),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(159),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(160),[]),chain,positive).
guideline_property(actual,'$guideline_id'(product,doc,1,ref(160),[]),chain,positive) :- guideline_property(actual,'$guideline_id'(product,doc,1,ref(161),[]),chain,positive).
guideline_cardinality(actual,'$guideline_id'(product,doc,1,ref(1),[]),na,eq,1).
