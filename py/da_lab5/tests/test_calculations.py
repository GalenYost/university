import math
import unittest
import scipy.stats as st
from da_lab5.calculations import (
    load_independent_dataset,
    calculate_base_statistics,
    calculate_confidence_intervals,
    check_normality,
    f_test_variance,
    levene_test_variance,
    independent_t_test,
    wilcoxon_rank_sum_test,
    compute_ranks
)

class TestCalculations(unittest.TestCase):
    def test_compute_ranks_ties(self):
        data = [10.0, 20.0, 20.0, 30.0]
        ranks = compute_ranks(data)
        self.assertEqual(ranks, [1.0, 2.5, 2.5, 4.0])

    def test_manual_example_section_5(self):
        # Example from manual Section 5
        x = [424.9, 353.1, 310.2, 422.0, 454.2, 390.6, 372.4]
        y = [102.9, 142.0, 353.1, 253.3, 169.9, 234.4, 277.9, 175.8]
        
        st_x = calculate_base_statistics(x)
        st_y = calculate_base_statistics(y)
        
        self.assertAlmostEqual(st_x["mean"], 389.629, places=2)
        self.assertAlmostEqual(st_y["mean"], 213.663, places=2)
        self.assertAlmostEqual(st_x["s_unbias_sq"], 2400.409, places=1)
        self.assertAlmostEqual(st_y["s_unbias_sq"], 6617.574, places=1)
        
        f_res = f_test_variance(x, y)
        self.assertAlmostEqual(f_res["f_stat"], 2.757, places=2)
        self.assertTrue(f_res["equal_variances"])
        
        t_res = independent_t_test(x, y, equal_var=True)
        self.assertAlmostEqual(t_res["t_stat"], 4.975, places=2)
        self.assertEqual(t_res["df"], 13)
        self.assertAlmostEqual(t_res["p_value"], 0.000254, places=4)
        self.assertTrue(t_res["is_significant"])
        
        w_res = wilcoxon_rank_sum_test(x, y)
        self.assertEqual(w_res["w1"], 82.5)
        self.assertEqual(w_res["w2"], 37.5)
        self.assertEqual(w_res["u_stat"], 1.5)
        self.assertAlmostEqual(w_res["u_z"], 3.067, places=2)
        self.assertEqual(w_res["w_crit_table"], (38, 74))
        self.assertTrue(w_res["is_significant"])

    def test_variant_14_data(self):
        s1, s2, l1, l2 = load_independent_dataset("14_1.txt")
        self.assertEqual(len(s1), 14)
        self.assertEqual(len(s2), 14)
        
        st1 = calculate_base_statistics(s1)
        st2 = calculate_base_statistics(s2)
        self.assertAlmostEqual(st1["mean"], 6.2857, places=3)
        self.assertAlmostEqual(st2["mean"], 6.6429, places=3)
        self.assertEqual(st1["median"], 6.5)
        self.assertEqual(st2["median"], 6.0)
        
        f_res = f_test_variance(s1, s2)
        self.assertTrue(f_res["equal_variances"])
        
        t_res = independent_t_test(s1, s2, equal_var=True)
        self.assertAlmostEqual(t_res["t_stat"], -0.3459, places=3)
        self.assertEqual(t_res["df"], 26)
        self.assertFalse(t_res["is_significant"])
        
        w_res = wilcoxon_rank_sum_test(s1, s2)
        self.assertEqual(w_res["w1"], 197.0)
        self.assertEqual(w_res["w2"], 209.0)
        self.assertEqual(w_res["w1"] + w_res["w2"], 28 * 29 / 2)
        self.assertFalse(w_res["is_significant"])

    def test_identical_samples(self):
        data = [1.0, 2.0, 3.0, 4.0, 5.0]
        t_res = independent_t_test(data, data, equal_var=True)
        self.assertTrue(t_res["is_identical"])
        self.assertEqual(t_res["t_stat"], 0.0)
        self.assertEqual(t_res["p_value"], 1.0)
        self.assertFalse(t_res["is_significant"])
        
        w_res = wilcoxon_rank_sum_test(data, data)
        self.assertTrue(w_res["is_identical"])
        self.assertEqual(w_res["u_z"], 0.0)
        self.assertEqual(w_res["p_value_norm"], 1.0)
        self.assertFalse(w_res["is_significant"])

    def test_welch_t_test(self):
        x = [1.0, 2.0, 3.0, 4.0, 5.0]
        y = [10.0, 20.0, 30.0, 40.0, 50.0]
        t_welch = independent_t_test(x, y, equal_var=False)
        scipy_welch = st.ttest_ind(x, y, equal_var=False)
        self.assertAlmostEqual(t_welch["t_stat"], float(scipy_welch.statistic), places=5)
        self.assertAlmostEqual(t_welch["p_value"], float(scipy_welch.pvalue), places=5)
        self.assertAlmostEqual(t_welch["df"], float(scipy_welch.df), places=5)

if __name__ == "__main__":
    unittest.main()
