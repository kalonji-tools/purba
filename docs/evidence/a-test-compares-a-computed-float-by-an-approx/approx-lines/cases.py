"""Write one project per form: one test for each line of the spec, and for each legal use."""
import pathlib, sys
form, out = sys.argv[1], pathlib.Path(sys.argv[2])
H = "from decimal import Decimal\nfrom fractions import Fraction\n\nfrom purba import approx, case\n\n\n"
both = {
 "ok_alone": "    got = 0.1 + 0.2\n    assert got == approx(0.3, abs=1e-9)",
 "ok_rel": "    got = 0.1 + 0.2\n    assert got == approx(0.3, rel=1e-9)",
 "ok_left": "    got = 0.1 + 0.2\n    assert approx(0.3, abs=1e-9) == got",
 "ok_fraction": "    got = Fraction(3, 10)\n    assert got == approx(0.3, abs=1e-9)",
 "ok_complex": "    got = 0.1 + 0.2 + 1j\n    assert got == approx(0.3 + 1j, abs=1e-9)",
 "ok_int": "    got = 3\n    assert got == approx(3.0, abs=1e-9)",
 "ok_negative": "    got = -0.1 - 0.2\n    assert got == approx(-0.3, abs=1e-9)",
 "ok_all": "    got = [0.1 + 0.2, 0.3]\n    assert all(item == approx(0.3, abs=1e-9) for item in got)",
 "ok_drift": "    drift = 0.1\n    assert abs(drift) < 0.5",
 "ok_gap_two_readings": "    a, b = 0.1, 0.2\n    assert abs(a - b) < 0.5",
 "l1_none": "    got = 0.3\n    assert got == approx(0.3)",
 "l2_both": "    got = 0.3\n    assert got == approx(0.3, abs=1e-9, rel=1e-9)",
 "l3_zero_rel": "    got = 0.0\n    assert got == approx(0, rel=1e-6)",
 "l4_ne": "    got = 0.3\n    assert got != approx(0.4, abs=1e-9)",
 "l4_lt": "    got = 0.3\n    assert got < approx(0.4, abs=1e-9)",
 "l4_in": "    got = 0.3\n    assert got in [approx(0.4, abs=1e-9)]",
 "l5_set": "    got = {0.3}\n    assert got == {approx(0.3, abs=1e-9)}",
 "l5_key": "    got = {0.3: 1}\n    assert got == {approx(0.3, abs=1e-9): 1}",
 "l6_gap": "    got = 0.1 + 0.2\n    assert abs(got - 0.3) < 1e-9",
 "l6_gap_flipped": "    got = 0.1 + 0.2\n    assert 1e-9 >= abs(0.3 - got)",
 "l7_round": "    got = 0.1 + 0.2\n    assert round(got, 9) == 0.3",
 "l7_round2": "    got = 0.1 + 0.2\n    assert round(got, 2) == 0.3",
 "l8_apart": "    got = 0.4\n    assert got == approx(0.3, abs=1e-9)",
 "l8_left": "    got = 0.4\n    assert approx(0.3, abs=1e-9) == got",
 "l10_decimal": "    got = Decimal('0.3')\n    assert got == approx(0.3, abs=1e-9)",
 "x_bool": "    got = True\n    assert got == approx(1.0, abs=1e-9)",
 "x_nan": "    got = float('nan')\n    assert got == approx(0.3, abs=1e-9)",
 "x_none": "    got = None\n    assert got == approx(0.3, abs=1e-9)",
 "x_word": "    got = 0.3\n    assert got == approx(0.3, places=3)",
 "x_unary": "    got = -0.3\n    assert got == -approx(0.3, abs=1e-9)",
 "x_nested": "    got = 0.3\n    assert got == approx(approx(0.3, abs=1e-9), abs=1e-9)",
 "x_name": "    want = 0.3\n    got = 0.3\n    assert got == approx(want, abs=1e-9)",
 "x_negative_tol": "    got = 0.3\n    assert got == approx(0.3, abs=-1)",
}
A = {
 "ok_deep": "    got = {'a': [(1, 0.1 + 0.2)]}\n    assert got == {'a': [(1, approx(0.3, abs=1e-9))]}",
 "l9_path": "    got = [[1, 0.4]]\n    assert got == [[1, approx(0.3, abs=1e-9)]]",
 "l9_wrong_name": "    got = [['x', 0.1 + 0.2]]\n    assert got == [['y', approx(0.3, abs=1e-9)]]",
 "x_whole": "    got = [0.3]\n    assert got == approx([0.3], abs=1e-9)",
}
B = {
 "ok_deep": "    got = {'a': [(1, 0.1 + 0.2)]}\n    assert got == approx({'a': [(1, 0.3)]}, abs=1e-9)",
 "ok_mixed": "    got = [['x', True, None, 0.1 + 0.2]]\n    assert got == approx([['x', True, None, 0.3]], abs=1e-9)",
 "l3_zero_inside": "    got = [0.3, 0.0]\n    assert got == approx([0.3, 0.0], rel=1e-6)",
 "l9_path": "    got = [[1, 0.4]]\n    assert got == approx([[1, 0.3]], abs=1e-9)",
 "l9_wrong_name": "    got = [['x', 0.1 + 0.2]]\n    assert got == approx([['y', 0.3]], abs=1e-9)",
 "x_bool_inside": "    got = [1]\n    assert got == approx([True], abs=1e-9)",
 "x_length": "    got = [0.3]\n    assert got == approx([0.3, 0.3], abs=1e-9)",
 "x_key": "    got = {'a': 0.3}\n    assert got == approx({'b': 0.3}, abs=1e-9)",
 "x_inside": "    got = [0.3]\n    assert got == [approx(0.3, abs=1e-9)]",
}
tests = both | (A if form == "each" else B)
(out / "pyproject.toml").write_text("[tool.purba]\n")
for name, body in tests.items():
    (out / f"test_{name}.py").write_text(f"{H}def test_it():\n{body}\n")
C = "def test_sum(a, b, expect):\n    got = a + b\n    assert got == expect\n\n\n"
(out / "test_c_ok.py").write_text(H + C + "tenths = case(test_sum, a=0.1, b=0.2, expect=approx(0.3, abs=1e-9))\nones = case(test_sum, a=1, b=1, expect=2)\n")
(out / "test_c_none.py").write_text(H + C + "tenths = case(test_sum, a=0.1, b=0.2, expect=approx(0.3))\n")
(out / "test_c_fail.py").write_text(H + C + "tenths = case(test_sum, a=0.1, b=0.3, expect=approx(0.3, abs=1e-9))\n")
S = "    # purba: suppress[{}] this case shows the departure\n"
(out / "test_s_hand.py").write_text(H + "# purba: suppress[tolerance-by-hand] the formula is the point\ndef test_it():\n" + both["l6_gap"] + "\n")
(out / "test_s_args.py").write_text(H + "# purba: suppress[piece-arguments] the formula is the point\ndef test_it():\n" + both["l1_none"] + "\n")
(out / "test_f_pytest.py").write_text("from pytest import approx\n\n\ndef test_it():\n" + both["ok_alone"] + "\n")
