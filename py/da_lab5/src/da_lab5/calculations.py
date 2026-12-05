import math
import random
import scipy.stats as st

WILCOXON_RANK_SUM_TABLE_005 = {
    (3, 5): (6, 21), (3, 6): (7, 23), (3, 7): (7, 26), (3, 8): (8, 28), (3, 9): (8, 31),
    (3, 10): (9, 33), (3, 11): (9, 36), (3, 12): (10, 38), (3, 13): (10, 41), (3, 14): (11, 43),
    (3, 15): (11, 46), (3, 16): (12, 48), (3, 17): (12, 51), (3, 18): (13, 53), (3, 19): (13, 56),
    (3, 20): (14, 58), (3, 21): (14, 61), (3, 22): (15, 63), (3, 23): (15, 66), (3, 24): (16, 68),
    (3, 25): (16, 71),
    (4, 4): (10, 26), (4, 5): (11, 29), (4, 6): (12, 32), (4, 7): (13, 35), (4, 8): (14, 38),
    (4, 9): (14, 42), (4, 10): (15, 45), (4, 11): (16, 48), (4, 12): (17, 51), (4, 13): (18, 54),
    (4, 14): (19, 57), (4, 15): (20, 60), (4, 16): (21, 63), (4, 17): (21, 67), (4, 18): (22, 70),
    (4, 19): (23, 73), (4, 20): (24, 76), (4, 21): (25, 79), (4, 22): (26, 82), (4, 23): (27, 85),
    (4, 24): (27, 89), (4, 25): (28, 92),
    (5, 5): (17, 38), (5, 6): (18, 42), (5, 7): (20, 45), (5, 8): (21, 49), (5, 9): (22, 53),
    (5, 10): (23, 57), (5, 11): (24, 61), (5, 12): (26, 64), (5, 13): (27, 68), (5, 14): (28, 72),
    (5, 15): (29, 76), (5, 16): (30, 80), (5, 17): (32, 83), (5, 18): (33, 87), (5, 19): (34, 91),
    (5, 20): (35, 95), (5, 21): (37, 98), (5, 22): (38, 102), (5, 23): (39, 106), (5, 24): (40, 110),
    (5, 25): (42, 113),
    (6, 6): (26, 52), (6, 7): (27, 57), (6, 8): (29, 61), (6, 9): (31, 65), (6, 10): (32, 70),
    (6, 11): (34, 74), (6, 12): (35, 79), (6, 13): (37, 83), (6, 14): (38, 88), (6, 15): (40, 92),
    (6, 16): (42, 96), (6, 17): (43, 101), (6, 18): (45, 105), (6, 19): (46, 110), (6, 20): (48, 114),
    (6, 21): (50, 118), (6, 22): (51, 123), (6, 23): (53, 127), (6, 24): (54, 132), (6, 25): (56, 136),
    (7, 7): (36, 69), (7, 8): (38, 74), (7, 9): (40, 79), (7, 10): (42, 84), (7, 11): (44, 89),
    (7, 12): (46, 94), (7, 13): (48, 99), (7, 14): (50, 104), (7, 15): (52, 109), (7, 16): (54, 114),
    (7, 17): (56, 119), (7, 18): (58, 124), (7, 19): (60, 129), (7, 20): (62, 134), (7, 21): (64, 139),
    (7, 22): (66, 144), (7, 23): (68, 149), (7, 24): (70, 154), (7, 25): (72, 159),
    (8, 8): (49, 87), (8, 9): (51, 93), (8, 10): (53, 99), (8, 11): (55, 105), (8, 12): (58, 110),
    (8, 13): (60, 116), (8, 14): (62, 122), (8, 15): (65, 127), (8, 16): (67, 133), (8, 17): (70, 138),
    (8, 18): (72, 144), (8, 19): (74, 150), (8, 20): (77, 155), (8, 21): (79, 161), (8, 22): (81, 167),
    (8, 23): (84, 172), (8, 24): (86, 178), (8, 25): (89, 183),
    (9, 9): (62, 109), (9, 10): (65, 115), (9, 11): (68, 121), (9, 12): (71, 127), (9, 13): (73, 134),
    (9, 14): (76, 140), (9, 15): (79, 146), (9, 16): (82, 152), (9, 17): (84, 159), (9, 18): (87, 165),
    (9, 19): (90, 171), (9, 20): (93, 177), (9, 21): (95, 184), (9, 22): (98, 190), (9, 23): (101, 196),
    (9, 24): (104, 202), (9, 25): (107, 208),
    (10, 10): (78, 132), (10, 11): (81, 139), (10, 12): (84, 146), (10, 13): (88, 152), (10, 14): (91, 159),
    (10, 15): (94, 166), (10, 16): (97, 173), (10, 17): (100, 180), (10, 18): (103, 187), (10, 19): (107, 193),
    (10, 20): (110, 200), (10, 21): (113, 207), (10, 22): (116, 214), (10, 23): (119, 221), (10, 24): (122, 228),
    (10, 25): (126, 234),
    (11, 11): (96, 157), (11, 12): (99, 165), (11, 13): (103, 172), (11, 14): (106, 180), (11, 15): (110, 187),
    (11, 16): (113, 195), (11, 17): (117, 202), (11, 18): (121, 209), (11, 19): (124, 217), (11, 20): (128, 224),
    (11, 21): (131, 232), (11, 22): (135, 239), (11, 23): (139, 246), (11, 24): (142, 254), (11, 25): (146, 261),
    (12, 12): (115, 185), (12, 13): (119, 193), (12, 14): (123, 201), (12, 15): (127, 209), (12, 16): (131, 217),
    (12, 17): (135, 225), (12, 18): (139, 233), (12, 19): (143, 241), (12, 20): (147, 249), (12, 21): (151, 257),
    (12, 22): (155, 265), (12, 23): (159, 273), (12, 24): (163, 281), (12, 25): (167, 289),
    (13, 13): (136, 215), (13, 14): (141, 223), (13, 15): (145, 232), (13, 16): (150, 240), (13, 17): (154, 249),
    (13, 18): (158, 258), (13, 19): (163, 266), (13, 20): (167, 275), (13, 21): (171, 284), (13, 22): (176, 292),
    (13, 23): (180, 301), (13, 24): (185, 309), (13, 25): (189, 318),
    (14, 14): (160, 246), (14, 15): (164, 256), (14, 16): (169, 265), (14, 17): (174, 274), (14, 18): (179, 283),
    (14, 19): (183, 293), (14, 20): (188, 302), (14, 21): (193, 311), (14, 22): (198, 320), (14, 23): (203, 329),
    (14, 24): (207, 339), (14, 25): (212, 348),
    (15, 15): (184, 281), (15, 16): (190, 290), (15, 17): (195, 300), (15, 18): (200, 310), (15, 19): (205, 320),
    (15, 20): (210, 330), (15, 21): (216, 339), (15, 22): (221, 349), (15, 23): (226, 359), (15, 24): (231, 369),
    (15, 25): (237, 378),
    (16, 16): (211, 317), (16, 17): (217, 327), (16, 18): (222, 338), (16, 19): (228, 348), (16, 20): (234, 358),
    (16, 21): (239, 369), (16, 22): (245, 379), (16, 23): (251, 389), (16, 24): (256, 400), (16, 25): (262, 410),
    (17, 17): (240, 355), (17, 18): (246, 366), (17, 19): (252, 377), (17, 20): (258, 388), (17, 21): (264, 399),
    (17, 22): (270, 410), (17, 23): (276, 421), (17, 24): (282, 432), (17, 25): (288, 443),
    (18, 18): (270, 396), (18, 19): (277, 407), (18, 20): (283, 419), (18, 21): (290, 430), (18, 22): (296, 442),
    (18, 23): (303, 453), (18, 24): (309, 465), (18, 25): (316, 476),
    (19, 19): (303, 438), (19, 20): (309, 451), (19, 21): (316, 463), (19, 22): (323, 475), (19, 23): (330, 487),
    (19, 24): (337, 499), (19, 25): (344, 511),
    (20, 20): (337, 483), (20, 21): (344, 496), (20, 22): (351, 509), (20, 23): (359, 521), (20, 24): (366, 534),
    (20, 25): (373, 547),
    (21, 21): (373, 530), (21, 22): (381, 543), (21, 23): (388, 557), (21, 24): (396, 570), (21, 25): (404, 583),
    (22, 22): (411, 579), (22, 23): (419, 593), (22, 24): (427, 607), (22, 25): (435, 621),
    (23, 23): (451, 630), (23, 24): (459, 645), (23, 25): (468, 659),
    (24, 24): (492, 684), (24, 25): (501, 699),
    (25, 25): (536, 739)
}

def get_mann_whitney_critical_value(n1: int, n2: int) -> int | None:
    min_n, max_n = min(n1, n2), max(n1, n2)
    pair = (min_n, max_n)
    if pair in WILCOXON_RANK_SUM_TABLE_005:
        wl, _ = WILCOXON_RANK_SUM_TABLE_005[pair]
        return wl - (min_n * (min_n + 1)) // 2
    return None

def get_wilcoxon_rank_sum_critical_values(n1: int, n2: int) -> tuple[int, int] | None:
    min_n, max_n = min(n1, n2), max(n1, n2)
    return WILCOXON_RANK_SUM_TABLE_005.get((min_n, max_n), None)

def parse_tokens(line: str) -> list[str]:
    line = line.strip()
    if not line or line.startswith("#"):
        return []
    for delim in [";", "\t", ","]:
        if delim in line and (line.count(delim) == 1 or delim != ","):
            parts = [p.strip() for p in line.split(delim) if p.strip()]
            if len(parts) >= 2:
                return parts
    return [p.strip() for p in line.split() if p.strip()]

def load_independent_dataset(file_path: str) -> tuple[list[float], list[float], str, str]:
    """
    Loads independent samples dataset from text file.
    Supports:
      1. Two columns: [value] [group_label] (e.g., 4 1 / 6 2, or 4 x / 6 y)
      2. Two parallel columns: [x_value] [y_value]
    Returns (sample1, sample2, label1, label2)
    """
    raw_lines = []
    with open(file_path, "r", encoding="utf-8") as f:
        for line in f:
            tokens = parse_tokens(line)
            if len(tokens) >= 2:
                raw_lines.append((tokens[0], tokens[1]))
                
    if not raw_lines:
        raise ValueError("У файлі немає даних у двох стовпцях.")

    second_col_set = set(t[1].lower() for t in raw_lines)
    is_grouped_format = False
    if len(second_col_set) == 2:
        is_grouped_format = True
    elif len(second_col_set) == 1:
        is_grouped_format = True

    if is_grouped_format:
        ordered_labels = []
        for _, lbl in raw_lines:
            if lbl not in ordered_labels:
                ordered_labels.append(lbl)
        
        lbl1 = ordered_labels[0]
        lbl2 = ordered_labels[1] if len(ordered_labels) > 1 else "2"
        s1, s2 = [], []
        for val_str, grp_str in raw_lines:
            try:
                v = float(val_str.replace(",", "."))
            except ValueError as exc:
                raise ValueError(f"У першому стовпці очікується число. Отримано «{val_str}».") from exc
            if grp_str == lbl1:
                s1.append(v)
            else:
                s2.append(v)
        return s1, s2, f"Група {lbl1}", f"Група {lbl2}"

    s1, s2 = [], []
    for t1, t2 in raw_lines:
        try:
            v1 = float(t1.replace(",", "."))
            s1.append(v1)
        except ValueError:
            pass
        try:
            v2 = float(t2.replace(",", "."))
            s2.append(v2)
        except ValueError:
            pass

    if not s1 or not s2:
        raise ValueError("Не вдалося зчитати дві числові вибірки. Перевірте вміст обох стовпців.")
    return s1, s2, "Вибірка X", "Вибірка Y"

def compute_ranks(values: list[float]) -> list[float]:
    """
    Computes ranks for values with standard fractional tie handling (average ranks).
    """
    if not values:
        return []
    indexed = sorted(enumerate(values), key=lambda item: item[1])
    ranks = [0.0] * len(values)
    i = 0
    n = len(indexed)
    while i < n:
        j = i
        while j + 1 < n and abs(indexed[j + 1][1] - indexed[i][1]) < 1e-9:
            j += 1
        avg_rank = (i + 1 + j + 1) / 2.0
        for k in range(i, j + 1):
            ranks[indexed[k][0]] = avg_rank
        i = j + 1
    return ranks

def calculate_base_statistics(data: list[float]) -> dict:
    """
    Calculates n, mean, median, unbias/bias variance and std dev, skewness A2, kurtosis E2.
    """
    n = len(data)
    if n == 0:
        raise ValueError("Вибірка порожня.")
    mean = sum(data) / n
    sorted_data = sorted(data)
    median = sorted_data[n // 2] if n % 2 != 0 else (sorted_data[n // 2 - 1] + sorted_data[n // 2]) / 2.0
    
    if n == 1:
        return {
            "n": 1, "mean": mean, "median": median,
            "s_unbias_sq": 0.0, "s_bias_sq": 0.0,
            "s_unbias": 0.0, "s_bias": 0.0,
            "skewness_a2": 0.0, "kurtosis_e2": 0.0
        }
    
    sum_sq = sum((val - mean) ** 2 for val in data)
    s_unbias_sq = sum_sq / (n - 1)
    s_bias_sq = sum_sq / n
    s_unbias = math.sqrt(s_unbias_sq)
    s_bias = math.sqrt(s_bias_sq)
    
    if sum_sq < 1e-12 or n < 4:
        a2 = 0.0
        e2 = 0.0
    else:
        sum_cube = sum((val - mean) ** 3 for val in data)
        sum_quad = sum((val - mean) ** 4 for val in data)
        a1 = sum_cube / (n * (s_bias ** 3))
        a2 = (math.sqrt(n * (n - 1)) / (n - 2)) * a1
        e1 = sum_quad / (n * (s_bias ** 4)) - 3.0
        e2 = ((n ** 2 - 1) / ((n - 2) * (n - 3))) * (e1 + 6.0 / (n + 1))

    return {
        "n": n,
        "mean": mean,
        "median": median,
        "s_unbias_sq": s_unbias_sq,
        "s_bias_sq": s_bias_sq,
        "s_unbias": s_unbias,
        "s_bias": s_bias,
        "skewness_a2": a2,
        "kurtosis_e2": e2
    }

def calculate_confidence_intervals(data: list[float], stats: dict, confidence_level: float = 0.95) -> dict:
    """
    Computes 95% (or 1-alpha) confidence intervals for mean and median.
    """
    n = stats["n"]
    if n < 2:
        m = stats["mean"]
        return {
            "mean_ci": (m, m), "median_ci": (stats["median"], stats["median"]),
            "s_unbias_ci": (0.0, 0.0), "skewness_ci": (0.0, 0.0), "kurtosis_ci": (0.0, 0.0)
        }
    
    alpha = 1.0 - confidence_level
    sorted_data = sorted(data)
    u_val = float(st.norm.ppf(1 - alpha / 2))
    t_val = float(st.t.ppf(1 - alpha / 2, df=n - 1))
    
    se_mean = stats["s_unbias"] / math.sqrt(n)
    mean_ci = (stats["mean"] - t_val * se_mean, stats["mean"] + t_val * se_mean)
    
    j_val = (n / 2.0) - u_val * (math.sqrt(n) / 2.0)
    k_val = (n / 2.0) + 1.0 + u_val * (math.sqrt(n) / 2.0)
    j_idx = max(0, min(n - 1, int(round(j_val)) - 1))
    k_idx = max(0, min(n - 1, int(round(k_val)) - 1))
    median_ci = (sorted_data[j_idx], sorted_data[k_idx])
    
    if stats["s_unbias"] < 1e-12:
        s_ci = (0.0, 0.0)
    else:
        chi2_lower = float(st.chi2.ppf(1 - alpha / 2, df=n - 1))
        chi2_upper = float(st.chi2.ppf(alpha / 2, df=n - 1))
        s_sq_sum = (n - 1) * (stats["s_unbias"] ** 2)
        s_ci = (math.sqrt(s_sq_sum / chi2_lower), math.sqrt(s_sq_sum / chi2_upper))
    
    if n >= 4 and stats["s_unbias"] >= 1e-12:
        se_skew = math.sqrt((6.0 * n * (n - 1)) / ((n - 2) * (n + 1) * (n + 3)))
        skew_ci = (stats["skewness_a2"] - u_val * se_skew, stats["skewness_a2"] + u_val * se_skew)
        
        se_kurt = math.sqrt((24.0 * n * (n - 1) ** 2) / ((n - 3) * (n - 2) * (n + 3) * (n + 5)))
        kurt_ci = (stats["kurtosis_e2"] - u_val * se_kurt, stats["kurtosis_e2"] + u_val * se_kurt)
    else:
        skew_ci = (stats["skewness_a2"], stats["skewness_a2"])
        kurt_ci = (stats["kurtosis_e2"], stats["kurtosis_e2"])

    return {
        "mean_ci": mean_ci,
        "median_ci": median_ci,
        "s_unbias_ci": s_ci,
        "skewness_ci": skew_ci,
        "kurtosis_ci": kurt_ci
    }

def check_normality(data: list[float], alpha: float = 0.05) -> list[dict]:
    n = len(data)
    results = []
    
    if n >= 3:
        w_stat, p_val = st.shapiro(data)
        is_norm = p_val >= alpha
        results.append({
            "test": "Критерій Шапіро–Вілка",
            "stat": f"W = {w_stat:.4f}",
            "crit": f"p = {p_val:.4g}",
            "p_val": p_val,
            "conclusion": "Відхилень не виявлено (p ≥ α)" if is_norm else "Є відхилення (p < α)",
            "is_normal": is_norm
        })
    else:
        results.append({
            "test": "Критерій Шапіро–Вілка",
            "stat": "—", "crit": "—", "p_val": None,
            "conclusion": "Недостатньо спостережень (n < 3)", "is_normal": False
        })
    
    if n >= 4:
        stats = calculate_base_statistics(data)
        if stats["s_unbias"] > 1e-12:
            se_a2 = math.sqrt((6.0 * n * (n - 1)) / ((n - 2) * (n + 1) * (n + 3)))
            se_e2 = math.sqrt((24.0 * n * (n - 1) ** 2) / ((n - 3) * (n - 2) * (n + 3) * (n + 5)))
            u_a = stats["skewness_a2"] / se_a2
            u_e = stats["kurtosis_e2"] / se_e2
            u_crit = float(st.norm.ppf(1 - alpha / 2))
            
            is_norm_a = abs(u_a) <= u_crit
            is_norm_e = abs(u_e) <= u_crit
            
            results.append({
                "test": "Критерій асиметрії",
                "stat": f"u_A = {u_a:.4f}",
                "crit": f"uкр = ±{u_crit:.4f}",
                "p_val": float(2.0 * (1.0 - st.norm.cdf(abs(u_a)))),
                "conclusion": "Відхилень не виявлено" if is_norm_a else "Є відхилення",
                "is_normal": is_norm_a
            })
            results.append({
                "test": "Критерій ексцесу",
                "stat": f"u_E = {u_e:.4f}",
                "crit": f"uкр = ±{u_crit:.4f}",
                "p_val": float(2.0 * (1.0 - st.norm.cdf(abs(u_e)))),
                "conclusion": "Відхилень не виявлено" if is_norm_e else "Є відхилення",
                "is_normal": is_norm_e
            })
    return results

def f_test_variance(x: list[float], y: list[float], alpha: float = 0.05) -> dict:
    """
    Fisher's F-test for equality of two variances.
    F = max(S1^2, S2^2) / min(S1^2, S2^2)
    """
    n1, n2 = len(x), len(y)
    if n1 < 2 or n2 < 2:
        raise ValueError("Для F-критерію потрібно щонайменше два спостереження в кожній вибірці.")
    
    st_x = calculate_base_statistics(x)
    st_y = calculate_base_statistics(y)
    s1_sq = st_x["s_unbias_sq"]
    s2_sq = st_y["s_unbias_sq"]

    if s1_sq < 1e-12 and s2_sq < 1e-12:
        return {
            "f_stat": 1.0, "df1": n1 - 1, "df2": n2 - 1, "p_value": 1.0,
            "f_crit": float(st.f.ppf(1 - alpha / 2, n1 - 1, n2 - 1)),
            "equal_variances": True, "s1_sq": 0.0, "s2_sq": 0.0,
            "conclusion": "Дисперсії обох вибірок дорівнюють нулю."
        }
    
    if s1_sq >= s2_sq:
        f_stat = s1_sq / max(1e-12, s2_sq)
        df1 = n1 - 1
        df2 = n2 - 1
    else:
        f_stat = s2_sq / max(1e-12, s1_sq)
        df1 = n2 - 1
        df2 = n1 - 1

    f_crit = float(st.f.ppf(1 - alpha / 2, df1, df2))
    p_value = float(2.0 * (1.0 - st.f.cdf(f_stat, df1, df2)))
    equal_variances = p_value >= alpha

    if equal_variances:
        conclusion = f"Немає підстав відхиляти H₀ (F = {f_stat:.4f} ≤ Fкр = {f_crit:.4f}, p = {p_value:.4f} ≥ {alpha}). Статистично значущої різниці між дисперсіями не виявлено."
    else:
        conclusion = f"Відхиляємо H₀ (F = {f_stat:.4f} > Fкр = {f_crit:.4f}, p = {p_value:.4f} < {alpha}). Дисперсії статистично значуще відрізняються."

    return {
        "f_stat": f_stat,
        "df1": df1,
        "df2": df2,
        "f_crit": f_crit,
        "p_value": p_value,
        "equal_variances": equal_variances,
        "s1_sq": s1_sq,
        "s2_sq": s2_sq,
        "conclusion": conclusion
    }

def levene_test_variance(x: list[float], y: list[float], alpha: float = 0.05) -> dict:
    """
    Levene's test for equality of variances (robust to non-normality).
    """
    try:
        res = st.levene(x, y)
        w_stat = float(res.statistic)
        p_val = float(res.pvalue)
        equal_variances = p_val >= alpha
        if equal_variances:
            conclusion = f"Немає підстав відхиляти H₀ (W = {w_stat:.4f}, p = {p_val:.4f} ≥ {alpha}). Статистично значущої різниці між дисперсіями не виявлено."
        else:
            conclusion = f"Відхиляємо H₀ (W = {w_stat:.4f}, p = {p_val:.4f} < {alpha}). Дисперсії статистично значуще відрізняються."
        return {
            "w_stat": w_stat,
            "p_value": p_val,
            "equal_variances": equal_variances,
            "conclusion": conclusion
        }
    except Exception:
        return {
            "w_stat": 0.0,
            "p_value": 1.0,
            "equal_variances": True,
            "conclusion": "Не вдалося обчислити статистику критерію Левене."
        }

def independent_t_test(x: list[float], y: list[float], equal_var: bool = True, alpha: float = 0.05) -> dict:
    """
    Self-implemented two-sample t-test:
    - If equal_var is True: Exact Student's two-sample t-test with pooled variance S^2.
    - If equal_var is False: Welch's t-test with Welch-Satterthwaite degrees of freedom.
    """
    n1, n2 = len(x), len(y)
    if n1 < 2 or n2 < 2:
        raise ValueError("Кожна вибірка має містити щонайменше два спостереження.")
    
    st1 = calculate_base_statistics(x)
    st2 = calculate_base_statistics(y)
    m1, m2 = st1["mean"], st2["mean"]
    s1_sq, s2_sq = st1["s_unbias_sq"], st2["s_unbias_sq"]

    if sorted(x) == sorted(y):
        df = n1 + n2 - 2
        t_crit = float(st.t.ppf(1 - alpha / 2, df=df))
        return {
            "test_name": "Двовибірковий t-критерій Стьюдента" if equal_var else "Двовибірковий t-критерій Велча",
            "t_stat": 0.0,
            "df": df,
            "p_value": 1.0,
            "t_crit": t_crit,
            "mean1": m1, "mean2": m2, "mean_diff": 0.0,
            "s1_sq": s1_sq, "s2_sq": s2_sq, "s_pooled_sq": s1_sq,
            "se_diff": 0.0,
            "is_identical": True,
            "is_significant": False,
            "equal_var": equal_var,
            "conclusion": "Вибірки збігаються. Немає підстав відхиляти H₀ (t = 0.0000, p = 1.0000)."
        }

    if equal_var:
        test_name = "Двовибірковий t-критерій Стьюдента"
        df = n1 + n2 - 2
        s_pooled_sq = ((n1 - 1) * s1_sq + (n2 - 1) * s2_sq) / df
        se_diff = math.sqrt(s_pooled_sq * (1.0 / n1 + 1.0 / n2))
        t_stat = (m1 - m2) / se_diff if se_diff > 1e-12 else 0.0
    else:
        test_name = "Двовибірковий t-критерій Велча"
        se_term1 = s1_sq / n1
        se_term2 = s2_sq / n2
        se_diff = math.sqrt(se_term1 + se_term2)
        denom_df = ((se_term1 ** 2) / (n1 - 1)) + ((se_term2 ** 2) / (n2 - 1))
        df = (se_diff ** 4) / denom_df if denom_df > 1e-12 else float(n1 + n2 - 2)
        s_pooled_sq = None
        t_stat = (m1 - m2) / se_diff if se_diff > 1e-12 else 0.0

    t_crit = float(st.t.ppf(1 - alpha / 2, df=df))
    p_value = float(2.0 * (1.0 - st.t.cdf(abs(t_stat), df=df)))
    is_significant = p_value < alpha

    if is_significant:
        conclusion = (
            f"Відхиляємо H₀ (|t| = {abs(t_stat):.4f} > tкр = {t_crit:.4f}, p = {p_value:.4f} < {alpha}). "
            f"Середні значення генеральних сукупностей статистично значуще відрізняються."
        )
    else:
        conclusion = (
            f"Немає підстав відхиляти H₀ (|t| = {abs(t_stat):.4f} ≤ tкр = {t_crit:.4f}, p = {p_value:.4f} ≥ {alpha}). "
            f"Статистично значущої різниці між середніми не виявлено."
        )

    return {
        "test_name": test_name,
        "t_stat": t_stat,
        "df": df,
        "p_value": p_value,
        "t_crit": t_crit,
        "mean1": m1,
        "mean2": m2,
        "mean_diff": m1 - m2,
        "s1_sq": s1_sq,
        "s2_sq": s2_sq,
        "s_pooled_sq": s_pooled_sq,
        "se_diff": se_diff,
        "is_identical": False,
        "is_significant": is_significant,
        "equal_var": equal_var,
        "conclusion": conclusion
    }

def wilcoxon_rank_sum_test(x: list[float], y: list[float], alpha: float = 0.05) -> dict:
    """
    Self-implemented Wilcoxon Rank-Sum test and Mann-Whitney U test.
    Builds Table 14 (pooled ordered ranking), calculates sums of ranks W1 and W2,
    Mann-Whitney inversions U1 and U2, small-sample tabular critical values (Tables B.2 & B.3),
    and normal asymptotic approximation u and p-value.
    """
    n1, n2 = len(x), len(y)
    n_total = n1 + n2

    combined = [(val, 1) for val in x] + [(val, 2) for val in y]
    combined_sorted = sorted(combined, key=lambda item: item[0])
    sorted_values = [item[0] for item in combined_sorted]
    ranks = compute_ranks(sorted_values)

    w1 = 0.0
    w2 = 0.0
    table14_rows = []
    
    for idx, ((val, grp), r) in enumerate(zip(combined_sorted, ranks), start=1):
        if grp == 1:
            w1 += r
            r1_str = f"{r:.1f}"
            r2_str = "-"
        else:
            w2 += r
            r1_str = "-"
            r2_str = f"{r:.1f}"

        table14_rows.append({
            "order": idx,
            "val": val,
            "group": grp,
            "rank": r,
            "rank1": r1_str,
            "rank2": r2_str
        })

    u1 = w1 - (n1 * (n1 + 1)) / 2.0
    u2 = (n1 * n2) - u1
    u_stat = min(u1, u2)

    table15_rows = []
    for i, x_val in enumerate(x, start=1):
        inv_count = 0.0
        for y_val in y:
            if x_val > y_val:
                inv_count += 1.0
            elif abs(x_val - y_val) < 1e-9:
                inv_count += 0.5
        table15_rows.append({
            "idx": i,
            "x_val": x_val,
            "inversions": inv_count
        })

    e_w1 = 0.5 * n1 * (n1 + n2 + 1)
    d_w1 = (1.0 / 12.0) * n1 * n2 * (n1 + n2 + 1)
    std_w1 = math.sqrt(d_w1)

    e_u1 = 0.5 * n1 * n2
    d_u1 = d_w1

    is_identical = (sorted(x) == sorted(y))
    if is_identical:
        u_z = 0.0
        p_val_norm = 1.0
    else:
        u_z = (w1 - e_w1) / std_w1
        p_val_norm = float(2.0 * (1.0 - st.norm.cdf(abs(u_z))))

    u_crit = float(st.norm.ppf(1 - alpha / 2))

    w_crit_table = get_wilcoxon_rank_sum_critical_values(n1, n2)
    u_crit_table = get_mann_whitney_critical_value(n1, n2)

    if n_total <= 25 and w_crit_table is not None:
        wl, wu = w_crit_table
        if n1 <= n2:
            test_w = w1
        else:
            test_w = w2
            wl, wu = get_wilcoxon_rank_sum_critical_values(n2, n1)
        
        if wl < test_w < wu:
            is_significant = False
            conclusion_w = f"Немає підстав відхиляти H₀ (W_L = {wl} < W = {test_w:.1f} < W_U = {wu}). Систематичного зсуву не виявлено."
        else:
            is_significant = True
            conclusion_w = f"Відхиляємо H₀ (W = {test_w:.1f} ≤ W_L={wl} або ≥ W_U={wu}). Виявлено систематичний зсув між розподілами."
    else:
        is_significant = abs(u_z) > u_crit or p_val_norm < alpha
        if is_significant:
            conclusion_w = (
                f"Відхиляємо H₀ (|u| = {abs(u_z):.4f} > uкр = {u_crit:.4f}, p = {p_val_norm:.4f} < {alpha}). "
                f"Виявлено статистично значущий зсув між розподілами."
            )
        else:
            conclusion_w = (
                f"Немає підстав відхиляти H₀ (|u| = {abs(u_z):.4f} ≤ uкр = {u_crit:.4f}, p = {p_val_norm:.4f} ≥ {alpha}). "
                f"Статистично значущого зсуву між розподілами не виявлено."
            )

    return {
        "n1": n1,
        "n2": n2,
        "n_total": n_total,
        "w1": w1,
        "w2": w2,
        "u1": u1,
        "u2": u2,
        "u_stat": u_stat,
        "e_w1": e_w1,
        "d_w1": d_w1,
        "std_w1": std_w1,
        "e_u1": e_u1,
        "d_u1": d_u1,
        "u_z": u_z,
        "u_crit": u_crit,
        "p_value_norm": p_val_norm,
        "w_crit_table": w_crit_table,
        "u_crit_table": u_crit_table,
        "is_identical": is_identical,
        "is_significant": is_significant,
        "table14_rows": table14_rows,
        "table15_rows": table15_rows,
        "conclusion": conclusion_w
    }

def analyze_central_tendencies(st_x: dict, ci_x: dict, st_y: dict, ci_y: dict, conf_level: float = 0.95) -> str:
    """
    Evaluates whether confidence intervals of means and medians overlap.
    """
    pct = int(round(conf_level * 100))
    m_ci_x = ci_x["mean_ci"]
    m_ci_y = ci_y["mean_ci"]
    med_ci_x = ci_x["median_ci"]
    med_ci_y = ci_y["median_ci"]

    mean_overlap = not (m_ci_x[1] < m_ci_y[0] or m_ci_y[1] < m_ci_x[0])
    med_overlap = not (med_ci_x[1] < med_ci_y[0] or med_ci_y[1] < med_ci_x[0])

    lines = [
        f"• Вибірка 1: середнє = {st_x['mean']:.4f}, {pct}%-й ДІ: [{m_ci_x[0]:.4f}; {m_ci_x[1]:.4f}] | медіана = {st_x['median']:.4f}, {pct}%-й ДІ: [{med_ci_x[0]:.4f}; {med_ci_x[1]:.4f}]",
        f"• Вибірка 2: середнє = {st_y['mean']:.4f}, {pct}%-й ДІ: [{m_ci_y[0]:.4f}; {m_ci_y[1]:.4f}] | медіана = {st_y['median']:.4f}, {pct}%-й ДІ: [{med_ci_y[0]:.4f}; {med_ci_y[1]:.4f}]"
    ]

    if mean_overlap and med_overlap:
        lines.append(
            f"{pct}%-ві довірчі інтервали перетинаються в обох випадках — і для середніх, і для медіан. "
            f"Попередньо це свідчить про близькість центральних тенденцій."
        )
    elif mean_overlap or med_overlap:
        lines.append(
            f"Довірчі інтервали перетинаються лише для одного показника: {'середнього' if mean_overlap else 'медіани'}. "
            f"Для остаточного висновку слід перевірити статистичні гіпотези."
        )
    else:
        lines.append(
            f"Довірчі інтервали для середніх і для медіан не перетинаються. "
            f"Це вказує на можливу різницю між центральними тенденціями."
        )

    return "\n".join(lines)
