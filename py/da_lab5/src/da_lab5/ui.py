import math
import numpy as np
import matplotlib.pyplot as plt
from matplotlib.backends.backend_tkagg import FigureCanvasTkAgg
import tkinter as tk
from tkinter import filedialog, messagebox, ttk
import scipy.stats as st

from .calculations import (
    load_independent_dataset, calculate_base_statistics,
    calculate_confidence_intervals, check_normality,
    f_test_variance, levene_test_variance, independent_t_test,
    wilcoxon_rank_sum_test, analyze_central_tendencies
)

def configure_ukrainian_dialogs(root: tk.Tk):
    messages = {
        "&Directory:": "&Тека:",
        "File &name:": "&Назва файлу:",
        "Files of &type:": "Т&ип файлу:",
        "Show &Hidden Files and Directories": "Показувати &приховані файли й теки",
        "&Open": "&Відкрити",
        "&Cancel": "&Скасувати",
        "&OK": "&Гаразд",
        "OK": "Гаразд",
        "ok": "Гаразд",
        'File "%1$s"  does not exist.': 'Файл «%1$s» не існує.',
        'File "%1$s" does not exist.': 'Файл «%1$s» не існує.',
        'Directory "%1$s" does not exist.': 'Тека «%1$s» не існує.',
        'Invalid file name "%1$s".': 'Некоректна назва файлу «%1$s».',
        'Cannot change to the directory "%1$s".\nPermission denied.': 'Немає доступу до теки «%1$s».',
    }
    root.tk.call("::msgcat::mclocale", "uk")
    for key, translation in messages.items():
        root.tk.call("namespace", "eval", "::tk", ("::msgcat::mcset", "uk", key, translation))


class StatsApp:
    def __init__(self, root: tk.Tk):
        self.root = root
        configure_ukrainian_dialogs(root)
        self.root.title("Лабораторна робота 5: Порівняння двох незалежних вибірок")
        self.root.geometry("1420x920")
        
        self.sample1: list[float] = []
        self.sample2: list[float] = []
        self.label1: str = "Вибірка 1 (X)"
        self.label2: str = "Вибірка 2 (Y)"
        self.current_file_path: str = ""
        
        self._build_ui()

    def _build_ui(self):
        top_frame = ttk.Frame(self.root, padding=8)
        top_frame.pack(fill=tk.X, side=tk.TOP)

        ttk.Button(top_frame, text="Відкрити файл...", command=self.open_file_dialog).pack(side=tk.LEFT, padx=5)
        self.file_label = ttk.Label(top_frame, text="Файл не вибрано", font=("sans-serif", 9, "bold"))
        self.file_label.pack(side=tk.LEFT, padx=10)

        ttk.Separator(top_frame, orient=tk.VERTICAL).pack(side=tk.LEFT, fill=tk.Y, padx=10)

        ttk.Label(top_frame, text="Рівень значущості (α):").pack(side=tk.LEFT, padx=(5, 2))
        self.conf_var = tk.StringVar(value="α = 0.05 (95%)")
        self.conf_cb = ttk.Combobox(
            top_frame, textvariable=self.conf_var,
            values=["α = 0.05 (95%)", "α = 0.01 (99%)", "α = 0.10 (90%)"],
            width=15, state="readonly"
        )
        self.conf_cb.pack(side=tk.LEFT, padx=5)
        self.conf_cb.bind("<<ComboboxSelected>>", lambda e: self.render_all())

        ttk.Label(top_frame, text="Кількість інтервалів гістограми:").pack(side=tk.LEFT, padx=(15, 2))
        self.bin_val_label = ttk.Label(top_frame, text="5")
        self.bin_slider = ttk.Scale(top_frame, from_=2, to=20, orient=tk.HORIZONTAL, command=self.on_bin_slider_move)
        self.bin_slider.pack(side=tk.LEFT, padx=5)
        self.bin_val_label.pack(side=tk.LEFT, padx=5)
        self.bin_slider.set(5)

        ttk.Separator(top_frame, orient=tk.VERTICAL).pack(side=tk.LEFT, fill=tk.Y, padx=10)
        
        ttk.Button(top_frame, text="Копіювати текст звіту", command=self.copy_full_report).pack(side=tk.RIGHT, padx=5)

        self.notebook = ttk.Notebook(self.root)
        self.notebook.pack(fill=tk.BOTH, expand=True, padx=10, pady=5)

        self.tab_summary = ttk.Frame(self.notebook, padding=8)
        self.notebook.add(self.tab_summary, text="Зведення та критерії")
        self._build_summary_tab()

        self.tab_ranks = ttk.Frame(self.notebook, padding=8)
        self.notebook.add(self.tab_ranks, text="Ранги та інверсії (таблиці 14 і 15)")
        self._build_ranks_tab()

        self.tab_charts = ttk.Frame(self.notebook, padding=8)
        self.notebook.add(self.tab_charts, text="Графіки")
        self._build_charts_tab()

        self.tab_report = ttk.Frame(self.notebook, padding=8)
        self.notebook.add(self.tab_report, text="Звіт для MS Word")
        self._build_report_tab()

    def _build_summary_tab(self):
        paned = ttk.PanedWindow(self.tab_summary, orient=tk.HORIZONTAL)
        paned.pack(fill=tk.BOTH, expand=True)

        left_frame = ttk.Frame(paned)
        paned.add(left_frame, weight=3)

        self.stats_title_label = ttk.Label(left_frame, text="1. Описові статистичні характеристики вибірок:", font=("sans-serif", 10, "bold"))
        self.stats_title_label.pack(anchor=tk.W, pady=(0, 2))
        stat_frame = ttk.Frame(left_frame)
        stat_frame.pack(fill=tk.X, pady=(0, 8))
        
        cols_stats = ("param", "x_val", "x_ci", "y_val", "y_ci")
        self.stats_tree = ttk.Treeview(stat_frame, columns=cols_stats, show="headings", height=7)
        self.stats_tree.heading("param", text="Статистична характеристика")
        self.stats_tree.heading("x_val", text="Вибірка 1 (X)")
        self.stats_tree.heading("x_ci", text="95%-й ДІ для X")
        self.stats_tree.heading("y_val", text="Вибірка 2 (Y)")
        self.stats_tree.heading("y_ci", text="95%-й ДІ для Y")
        
        self.stats_tree.column("param", width=220, anchor=tk.W)
        self.stats_tree.column("x_val", width=110, anchor=tk.CENTER)
        self.stats_tree.column("x_ci", width=180, anchor=tk.CENTER)
        self.stats_tree.column("y_val", width=110, anchor=tk.CENTER)
        self.stats_tree.column("y_ci", width=180, anchor=tk.CENTER)
        self.stats_tree.pack(fill=tk.X)

        ttk.Label(left_frame, text="2. Перевірка рівності дисперсій (вибір критерію Стьюдента / Велча):", font=("sans-serif", 10, "bold")).pack(anchor=tk.W, pady=(4, 2))
        var_frame = ttk.Frame(left_frame)
        var_frame.pack(fill=tk.X, pady=(0, 8))

        cols_var = ("test", "stat", "crit", "pval", "conclusion")
        self.var_tree = ttk.Treeview(var_frame, columns=cols_var, show="headings", height=2)
        self.var_tree.heading("test", text="Критерій рівності дисперсій")
        self.var_tree.heading("stat", text="Статистика")
        self.var_tree.heading("crit", text="Критичне значення (ν)")
        self.var_tree.heading("pval", text="p-значення")
        self.var_tree.heading("conclusion", text="Висновок щодо дисперсій")

        self.var_tree.column("test", width=220, anchor=tk.W)
        self.var_tree.column("stat", width=110, anchor=tk.CENTER)
        self.var_tree.column("crit", width=160, anchor=tk.CENTER)
        self.var_tree.column("pval", width=100, anchor=tk.CENTER)
        self.var_tree.column("conclusion", width=220, anchor=tk.W)
        self.var_tree.pack(fill=tk.X)

        ttk.Label(left_frame, text="3. Результати порівняння вибірок (параметричний та ранговий критерії):", font=("sans-serif", 10, "bold")).pack(anchor=tk.W, pady=(4, 2))
        hyp_frame = ttk.Frame(left_frame)
        hyp_frame.pack(fill=tk.X, pady=(0, 8))

        cols_hyp = ("test", "stat", "crit", "pval", "conclusion")
        self.hyp_tree = ttk.Treeview(hyp_frame, columns=cols_hyp, show="headings", height=3)
        self.hyp_tree.heading("test", text="Критерій")
        self.hyp_tree.heading("stat", text="Статистика")
        self.hyp_tree.heading("crit", text="Критичне значення")
        self.hyp_tree.heading("pval", text="p-значення")
        self.hyp_tree.heading("conclusion", text="Рішення (H₀)")

        self.hyp_tree.column("test", width=220, anchor=tk.W)
        self.hyp_tree.column("stat", width=130, anchor=tk.CENTER)
        self.hyp_tree.column("crit", width=160, anchor=tk.CENTER)
        self.hyp_tree.column("pval", width=100, anchor=tk.CENTER)
        self.hyp_tree.column("conclusion", width=200, anchor=tk.W)
        self.hyp_tree.pack(fill=tk.X)

        ttk.Label(left_frame, text="4. Перевірка нормальності розподілу кожної вибірки:", font=("sans-serif", 10, "bold")).pack(anchor=tk.W, pady=(4, 2))
        norm_frame = ttk.Frame(left_frame)
        norm_frame.pack(fill=tk.X, pady=(0, 5))

        cols_norm = ("sample", "test", "stat", "crit", "conclusion")
        self.norm_tree = ttk.Treeview(norm_frame, columns=cols_norm, show="headings", height=4)
        self.norm_tree.heading("sample", text="Вибірка")
        self.norm_tree.heading("test", text="Критерій нормальності")
        self.norm_tree.heading("stat", text="Статистика")
        self.norm_tree.heading("crit", text="Поріг / p-значення")
        self.norm_tree.heading("conclusion", text="Висновок")

        self.norm_tree.column("sample", width=120, anchor=tk.CENTER)
        self.norm_tree.column("test", width=190, anchor=tk.W)
        self.norm_tree.column("stat", width=120, anchor=tk.CENTER)
        self.norm_tree.column("crit", width=140, anchor=tk.CENTER)
        self.norm_tree.column("conclusion", width=190, anchor=tk.W)
        self.norm_tree.pack(fill=tk.X)

        right_frame = ttk.Frame(paned, padding=5)
        paned.add(right_frame, weight=2)

        ttk.Label(right_frame, text="Аналіз центральних тенденцій та висновки:", font=("sans-serif", 10, "bold")).pack(anchor=tk.W, pady=(0, 5))
        self.summary_text = tk.Text(right_frame, wrap=tk.WORD, font=("Courier", 10), padx=8, pady=8)
        self.summary_text.pack(fill=tk.BOTH, expand=True)

    def _build_ranks_tab(self):
        ttk.Label(
            self.tab_ranks,
            text="Таблиця 14. Розрахунок статистики критерію суми рангів Вілкоксона:",
            font=("sans-serif", 10, "bold")
        ).pack(anchor=tk.W, pady=(0, 5))

        btn_box = ttk.Frame(self.tab_ranks)
        btn_box.pack(fill=tk.X, pady=(0, 5))
        ttk.Button(btn_box, text="Копіювати таблицю 14", command=self.copy_tab14).pack(side=tk.LEFT)
        self.w_formula_label = ttk.Label(btn_box, text="", font=("sans-serif", 9))
        self.w_formula_label.pack(side=tk.LEFT, padx=20)

        paned = ttk.PanedWindow(self.tab_ranks, orient=tk.VERTICAL)
        paned.pack(fill=tk.BOTH, expand=True)

        top_frame = ttk.Frame(paned)
        paned.add(top_frame, weight=3)

        cols = ("idx", "val", "group", "rank", "rank1", "rank2")
        self.tab14_tree = ttk.Treeview(top_frame, columns=cols, show="headings")
        self.tab14_tree.heading("idx", text="№")
        self.tab14_tree.heading("val", text="Значення (x)")
        self.tab14_tree.heading("group", text="Вибірка (1 або 2)")
        self.tab14_tree.heading("rank", text="Ранг r_i")
        self.tab14_tree.heading("rank1", text="Ранг r(x_1,i) для вибірки 1")
        self.tab14_tree.heading("rank2", text="Ранг r(x_2,i) для вибірки 2")

        for col in cols:
            self.tab14_tree.column(col, width=130, anchor=tk.CENTER)

        scroll_y = ttk.Scrollbar(top_frame, orient=tk.VERTICAL, command=self.tab14_tree.yview)
        self.tab14_tree.configure(yscroll=scroll_y.set)
        self.tab14_tree.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)
        scroll_y.pack(side=tk.RIGHT, fill=tk.Y)

        bottom_frame = ttk.Frame(paned)
        paned.add(bottom_frame, weight=2)
        
        ttk.Label(bottom_frame, text="Таблиця 15. Розрахунок кількості інверсій для елементів першої вибірки (Манна–Уїтні):", font=("sans-serif", 9, "bold")).pack(anchor=tk.W, pady=(5, 2))
        cols15 = ("idx", "val", "inv")
        self.tab15_tree = ttk.Treeview(bottom_frame, columns=cols15, show="headings", height=5)
        self.tab15_tree.heading("idx", text="Порядковий номер i")
        self.tab15_tree.heading("val", text="Елемент вибірки 1 (x_1,i)")
        self.tab15_tree.heading("inv", text="Кількість інверсій v_{1,i}")
        for col in cols15:
            self.tab15_tree.column(col, width=150, anchor=tk.CENTER)
        self.tab15_tree.pack(fill=tk.BOTH, expand=True)

    def _build_charts_tab(self):
        self.fig, (self.ax1, self.ax2) = plt.subplots(1, 2, figsize=(11.5, 5))
        self.canvas = FigureCanvasTkAgg(self.fig, master=self.tab_charts)
        self.canvas.get_tk_widget().pack(fill=tk.BOTH, expand=True)

    def _build_report_tab(self):
        btn_box = ttk.Frame(self.tab_report)
        btn_box.pack(fill=tk.X, pady=(0, 5))
        ttk.Button(btn_box, text="Копіювати звіт", command=self.copy_full_report).pack(side=tk.LEFT)
        ttk.Label(btn_box, text="Розділи 3 і 4 можна вставити в документ Word.").pack(side=tk.LEFT, padx=15)

        self.report_text = tk.Text(self.tab_report, wrap=tk.WORD, font=("Courier", 10), padx=10, pady=10)
        scroll_rep = ttk.Scrollbar(self.tab_report, orient=tk.VERTICAL, command=self.report_text.yview)
        self.report_text.configure(yscroll=scroll_rep.set)
        self.report_text.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)
        scroll_rep.pack(side=tk.RIGHT, fill=tk.Y)

    def _get_alpha(self) -> float:
        conf_str = self.conf_var.get()
        if "0.01" in conf_str:
            return 0.01
        elif "0.10" in conf_str:
            return 0.10
        return 0.05

    def on_bin_slider_move(self, val):
        if hasattr(self, "bin_val_label"):
            self.bin_val_label.config(text=str(int(float(val))))
        if getattr(self, "sample1", None) and getattr(self, "sample2", None):
            self.draw_charts(int(float(val)))

    def load_data_from_path(self, file_path: str):
        try:
            s1, s2, l1, l2 = load_independent_dataset(file_path)
            if min(len(s1), len(s2)) < 2:
                raise ValueError("Кожна вибірка має містити щонайменше два спостереження.")
            self.sample1 = s1
            self.sample2 = s2
            self.label1 = l1
            self.label2 = l2
            self.current_file_path = file_path
            
            n1, n2 = len(s1), len(s2)
            fname = file_path.split("/")[-1]
            self.file_label.config(text=f"{fname} (N1 = {n1}, N2 = {n2})")
            
            default_bins = max(2, int(round(1 + math.log2(n1 + n2))))
            self.bin_slider.set(default_bins)
            self.bin_val_label.config(text=str(default_bins))
            
            self.render_all()
        except UnicodeDecodeError:
            messagebox.showerror("Помилка читання", "Збережіть файл у кодуванні UTF-8 і відкрийте його ще раз.")
        except FileNotFoundError:
            messagebox.showerror("Помилка читання", f"Файл «{file_path}» не знайдено.")
        except PermissionError:
            messagebox.showerror("Помилка читання", f"Немає доступу до файлу «{file_path}».")
        except OSError:
            messagebox.showerror("Помилка читання", f"Не вдалося відкрити файл «{file_path}».")
        except ValueError as err:
            messagebox.showerror("Помилка", f"Не вдалося зчитати файл:\n{err}")

    def open_file_dialog(self):
        file_path = filedialog.askopenfilename(
            title="Відкрити файл із даними",
            filetypes=[("Текстові файли", "*.txt"), ("Файли CSV", "*.csv"), ("Усі файли", "*.*")]
        )
        if file_path:
            self.load_data_from_path(file_path)

    def render_all(self):
        if not self.sample1 or not self.sample2:
            return

        alpha = self._get_alpha()
        conf_level = 1.0 - alpha
        conf_pct = int(round(conf_level * 100))

        self.stats_title_label.config(text=f"1. Описові статистичні характеристики вибірок ({conf_pct}%-й ДІ):")
        self.stats_tree.heading("x_val", text=f"{self.label1}")
        self.stats_tree.heading("x_ci", text=f"{conf_pct}%-й ДІ ({self.label1})")
        self.stats_tree.heading("y_val", text=f"{self.label2}")
        self.stats_tree.heading("y_ci", text=f"{conf_pct}%-й ДІ ({self.label2})")

        st1 = calculate_base_statistics(self.sample1)
        st2 = calculate_base_statistics(self.sample2)

        ci1 = calculate_confidence_intervals(self.sample1, st1, conf_level)
        ci2 = calculate_confidence_intervals(self.sample2, st2, conf_level)

        self.stats_tree.delete(*self.stats_tree.get_children())
        rows = [
            ("Обсяг вибірки (N)", f"{st1['n']}", "-", f"{st2['n']}", "-"),
            ("Середнє арифметичне (x̄)", f"{st1['mean']:.4f}", f"[{ci1['mean_ci'][0]:.4f}; {ci1['mean_ci'][1]:.4f}]", f"{st2['mean']:.4f}", f"[{ci2['mean_ci'][0]:.4f}; {ci2['mean_ci'][1]:.4f}]"),
            ("Медіана (Me)", f"{st1['median']:.4f}", f"[{ci1['median_ci'][0]:.4f}; {ci1['median_ci'][1]:.4f}]", f"{st2['median']:.4f}", f"[{ci2['median_ci'][0]:.4f}; {ci2['median_ci'][1]:.4f}]"),
            ("Незміщена дисперсія (S²)", f"{st1['s_unbias_sq']:.4f}", "-", f"{st2['s_unbias_sq']:.4f}", "-"),
            ("Стандартне відхилення (S)", f"{st1['s_unbias']:.4f}", f"[{ci1['s_unbias_ci'][0]:.4f}; {ci1['s_unbias_ci'][1]:.4f}]", f"{st2['s_unbias_ci'][0]:.4f}" if False else f"{st2['s_unbias']:.4f}", f"[{ci2['s_unbias_ci'][0]:.4f}; {ci2['s_unbias_ci'][1]:.4f}]"),
            ("Коефіцієнт асиметрії (A₂)", f"{st1['skewness_a2']:.4f}", f"[{ci1['skewness_ci'][0]:.4f}; {ci1['skewness_ci'][1]:.4f}]", f"{st2['skewness_a2']:.4f}", f"[{ci2['skewness_ci'][0]:.4f}; {ci2['skewness_ci'][1]:.4f}]"),
            ("Коефіцієнт ексцесу (E₂)", f"{st1['kurtosis_e2']:.4f}", f"[{ci1['kurtosis_ci'][0]:.4f}; {ci1['kurtosis_ci'][1]:.4f}]", f"{st2['kurtosis_e2']:.4f}", f"[{ci2['kurtosis_ci'][0]:.4f}; {ci2['kurtosis_ci'][1]:.4f}]"),
        ]
        for r in rows:
            self.stats_tree.insert("", tk.END, values=r)

        f_res = f_test_variance(self.sample1, self.sample2, alpha)
        lev_res = levene_test_variance(self.sample1, self.sample2, alpha)

        self.var_tree.delete(*self.var_tree.get_children())
        self.var_tree.insert("", tk.END, values=(
            "F-критерій Фішера",
            f"F = {f_res['f_stat']:.4f}",
            f"Fкр = {f_res['f_crit']:.4f} (v1={f_res['df1']}, v2={f_res['df2']})",
            f"{f_res['p_value']:.4f}",
            "Дисперсії рівні" if f_res['equal_variances'] else "Дисперсії відмінні"
        ))
        self.var_tree.insert("", tk.END, values=(
            "Критерій Левене (стійкий)",
            f"W = {lev_res['w_stat']:.4f}",
            "-",
            f"{lev_res['p_value']:.4f}",
            "Дисперсії рівні (однорідні)" if lev_res['equal_variances'] else "Дисперсії відмінні"
        ))

        equal_var = lev_res['equal_variances']
        t_res = independent_t_test(self.sample1, self.sample2, equal_var=equal_var, alpha=alpha)

        w_res = wilcoxon_rank_sum_test(self.sample1, self.sample2, alpha=alpha)

        self.hyp_tree.delete(*self.hyp_tree.get_children())
        t_desc = f"{t_res['test_name']}"
        t_dec = "Відхиляємо H₀ (середні різні)" if t_res['is_significant'] else "Не відхиляємо H₀"
        self.hyp_tree.insert("", tk.END, values=(
            t_desc,
            f"t = {t_res['t_stat']:.4f}",
            f"tкр = ±{t_res['t_crit']:.4f} (ν={t_res['df']:.1f})",
            f"{t_res['p_value']:.4f}",
            t_dec
        ))

        w_dec = "Відхиляємо H₀ (є зсув)" if w_res['is_significant'] else "Не відхиляємо H₀"
        w_crit_str = f"W_L={w_res['w_crit_table'][0]}, W_U={w_res['w_crit_table'][1]}" if (w_res['n_total'] <= 25 and w_res['w_crit_table']) else f"uкр = ±{w_res['u_crit']:.2f}"
        w_stat_str = f"W1={w_res['w1']:.1f}, W2={w_res['w2']:.1f} (u={w_res['u_z']:.2f})"
        self.hyp_tree.insert("", tk.END, values=(
            "Критерій суми рангів Вілкоксона",
            w_stat_str,
            w_crit_str,
            f"{w_res['p_value_norm']:.4f}",
            w_dec
        ))

        u_crit_str = f"Uкр={w_res['u_crit_table']}" if (w_res['n_total'] <= 25 and w_res['u_crit_table'] is not None) else f"uкр = ±{w_res['u_crit']:.2f}"
        self.hyp_tree.insert("", tk.END, values=(
            "Критерій Манна–Уїтні (еквівалент)",
            f"U={w_res['u_stat']:.1f} (U1={w_res['u1']:.1f}, U2={w_res['u2']:.1f})",
            u_crit_str,
            f"{w_res['p_value_norm']:.4f}",
            w_dec
        ))

        self.norm_tree.delete(*self.norm_tree.get_children())
        norm1 = check_normality(self.sample1, alpha)
        for nr in norm1:
            self.norm_tree.insert("", tk.END, values=(self.label1, nr["test"], nr["stat"], nr["crit"], nr["conclusion"]))
        norm2 = check_normality(self.sample2, alpha)
        for nr in norm2:
            self.norm_tree.insert("", tk.END, values=(self.label2, nr["test"], nr["stat"], nr["crit"], nr["conclusion"]))

        ct_analysis = analyze_central_tendencies(st1, ci1, st2, ci2, conf_level)
        both_agree = (t_res["is_significant"] == w_res["is_significant"])
        shapiro_results = [norm1[0], norm2[0]]
        if any(result["p_val"] is None for result in shapiro_results):
            normality = "Для перевірки нормальності потрібно щонайменше три спостереження в кожній вибірці."
        elif all(result["is_normal"] for result in shapiro_results):
            normality = "Критерій Шапіро–Вілка не виявив відхилень від нормальності в жодній вибірці."
        else:
            groups = [name for name, result in zip((self.label1, self.label2), shapiro_results) if not result["is_normal"]]
            normality = "Критерій Шапіро–Вілка виявив відхилення від нормальності (" + ", ".join(groups) + ")."

        agreement = "Обидва критерії дали узгоджені результати." if both_agree else "Висновки двох критеріїв різняться."
        if all(result["is_normal"] for result in shapiro_results):
            recommendation = "Для порівняння середніх доцільно застосувати t-критерій."
        else:
            recommendation = "За цих умов доцільно скористатися ранговим критерієм Вілкоксона."
        if t_res["is_significant"]:
            answer = "За t-критерієм середні оцінки обслуговування у двох вікових групах статистично значуще відрізняються."
        else:
            answer = "За t-критерієм статистично значущої різниці між середніми оцінками обслуговування у двох вікових групах не виявлено."

        comp_lines = ["\nПорівняння критеріїв", agreement, normality, recommendation, answer]

        self.summary_text.delete("1.0", tk.END)
        self.summary_text.insert(tk.END, "ПОПЕРЕДНІЙ АНАЛІЗ ЦЕНТРАЛЬНИХ ТЕНДЕНЦІЙ:\n" + ct_analysis + "\n" + "\n".join(comp_lines))

        self.tab14_tree.delete(*self.tab14_tree.get_children())
        for row in w_res["table14_rows"]:
            self.tab14_tree.insert("", tk.END, values=(
                row["order"], f"{row['val']:.4g}", f"Вибірка {row['group']}",
                f"{row['rank']:.1f}", row["rank1"], row["rank2"]
            ))
        self.tab14_tree.insert("", tk.END, values=(
            "Разом ∑", "-", "-", f"{sum(r['rank'] for r in w_res['table14_rows']):.1f}",
            f"W1 = {w_res['w1']:.1f}", f"W2 = {w_res['w2']:.1f}"
        ), tags=("total",))
        self.tab14_tree.tag_configure("total", background="#f0f0f0", font=("sans-serif", 9, "bold"))

        crit_info = f"W_L = {w_res['w_crit_table'][0]}, W_U = {w_res['w_crit_table'][1]}" if w_res['w_crit_table'] else f"uкр = ±{w_res['u_crit']:.2f}"
        self.w_formula_label.config(
            text=f"N1 = {w_res['n1']}, N2 = {w_res['n2']},  W1 = {w_res['w1']:.1f}, W2 = {w_res['w2']:.1f},  {crit_info},  E{{W1}} = {w_res['e_w1']:.1f}, D{{W1}} = {w_res['d_w1']:.2f},  u = {w_res['u_z']:.2f},  p = {w_res['p_value_norm']:.4f}"
        )

        self.tab15_tree.delete(*self.tab15_tree.get_children())
        for rk in w_res["table15_rows"]:
            self.tab15_tree.insert("", tk.END, values=(rk["idx"], f"{rk['x_val']:.4g}", f"{rk['inversions']:.1f}"))
        self.tab15_tree.insert("", tk.END, values=(
            "Разом U1", "-", f"U1 = {w_res['u1']:.1f} (U2 = {w_res['u2']:.1f}, U = {w_res['u_stat']:.1f})"
        ), tags=("total",))
        self.tab15_tree.tag_configure("total", background="#f0f0f0", font=("sans-serif", 9, "bold"))

        self.draw_charts(int(self.bin_slider.get()))

        self._generate_report_text(st1, st2, f_res, lev_res, t_res, w_res, norm1, norm2, conf_level, ct_analysis, normality, agreement, recommendation, answer)

    def draw_charts(self, num_bins: int):
        self.ax1.clear()
        self.ax2.clear()

        if not self.sample1 or not self.sample2:
            return

        bins = np.linspace(min(min(self.sample1), min(self.sample2)), max(max(self.sample1), max(self.sample2)), num_bins + 1)
        self.ax1.hist(self.sample1, bins=bins, alpha=0.5, color="#1f77b4", edgecolor="black", density=True, label=f"{self.label1}")
        self.ax1.hist(self.sample2, bins=bins, alpha=0.5, color="#ff7f0e", edgecolor="black", density=True, label=f"{self.label2}")

        st1 = calculate_base_statistics(self.sample1)
        st2 = calculate_base_statistics(self.sample2)

        x_span = np.linspace(min(self.sample1 + self.sample2) - 1, max(self.sample1 + self.sample2) + 1, 150)
        if st1["s_unbias"] > 1e-4:
            pdf1 = st.norm.pdf(x_span, st1["mean"], st1["s_unbias"])
            self.ax1.plot(x_span, pdf1, color="#1f77b4", linewidth=1.8, linestyle="--", label=f"Нормальна крива ({self.label1})")
        if st2["s_unbias"] > 1e-4:
            pdf2 = st.norm.pdf(x_span, st2["mean"], st2["s_unbias"])
            self.ax1.plot(x_span, pdf2, color="#ff7f0e", linewidth=1.8, linestyle="--", label=f"Нормальна крива ({self.label2})")

        self.ax1.axvline(st1["mean"], color="#1f77b4", linestyle="-", linewidth=1.5, label=f"x̄1 = {st1['mean']:.2f}")
        self.ax1.axvline(st2["mean"], color="#ff7f0e", linestyle="-", linewidth=1.5, label=f"x̄2 = {st2['mean']:.2f}")

        self.ax1.set_title("Гістограми та криві нормального розподілу")
        self.ax1.set_xlabel("Значення ознаки")
        self.ax1.set_ylabel("Щільність імовірності")
        self.ax1.legend(fontsize=8)
        self.ax1.grid(True, linestyle="--", alpha=0.5)

        box_data = [self.sample1, self.sample2]
        box = self.ax2.boxplot(box_data, tick_labels=[self.label1, self.label2], patch_artist=True, showmeans=True)
        colors = ["#1f77b4", "#ff7f0e"]
        for patch, color in zip(box["boxes"], colors):
            patch.set_facecolor(color)
            patch.set_alpha(0.6)

        self.ax2.set_title("Діаграми розмаху")
        self.ax2.set_ylabel("Значення ознаки")
        self.ax2.grid(True, linestyle="--", alpha=0.5)

        self.fig.tight_layout()
        self.canvas.draw()

    def _generate_report_text(self, st1, st2, f_res, lev_res, t_res, w_res, norm1, norm2,
                              conf_level, ct_analysis, normality, agreement, recommendation, answer):
        alpha = self._get_alpha()
        conf_pct = int(round(conf_level * 100))

        lines = []
        lines.append("РОЗДІЛ 3. РЕЗУЛЬТАТИ АНАЛІЗУ\n")
        lines.append("1. Обґрунтування незалежності вибірок:")
        lines.append("   Вибірки є незалежними, оскільки вони складаються зі спостережень над")
        lines.append("   різними, не пов'язаними між собою об'єктами (респондентами).")
        lines.append(f"   Перша група — це клієнти компанії віком до 25 років (обсяг N1 = {st1['n']}),")
        lines.append(f"   друга група — клієнти компанії віком від 25 до 40 років (обсяг N2 = {st2['n']}).\n")
        
        lines.append("2. Статистичні характеристики вибірок:")
        lines.append(f"   • {self.label1}: N = {st1['n']}, x̄ = {st1['mean']:.4f}, Me = {st1['median']:.4f}, S = {st1['s_unbias']:.4f}, A2 = {st1['skewness_a2']:.4f}, E2 = {st1['kurtosis_e2']:.4f}")
        lines.append(f"   • {self.label2}: N = {st2['n']}, x̄ = {st2['mean']:.4f}, Me = {st2['median']:.4f}, S = {st2['s_unbias']:.4f}, A2 = {st2['skewness_a2']:.4f}, E2 = {st2['kurtosis_e2']:.4f}\n")
        
        lines.append(f"3. Аналіз близькості центральних тенденцій за довірчими інтервалами ({conf_pct} %):")
        lines.append(ct_analysis + "\n")

        lines.append("4. Результати перевірки на нормальність розподілу:")
        lines.append(f"   • {self.label1}:")
        for nr in norm1:
            lines.append(f"     - {nr['test']}: {nr['stat']}, {nr['crit']} — {nr['conclusion']}")
        lines.append(f"   • {self.label2}:")
        for nr in norm2:
            lines.append(f"     - {nr['test']}: {nr['stat']}, {nr['crit']} — {nr['conclusion']}")
        lines.append(normality + "\n")

        lines.append("5. Перевірка рівності дисперсій (перед t-критерієм):")
        lines.append(f"   • F-критерій: F = {f_res['f_stat']:.4f}, v1 = {f_res['df1']}, v2 = {f_res['df2']}, Fкр = {f_res['f_crit']:.4f}, p = {f_res['p_value']:.4f}")
        lines.append(f"     Висновок за F-критерієм: {f_res['conclusion']}")
        lines.append(f"   • Критерій Левене: W = {lev_res['w_stat']:.4f}, p = {lev_res['p_value']:.4f}")
        lines.append(f"     Висновок за Левене: {lev_res['conclusion']}")
        lines.append(f"   За результатом критерію Левене для порівняння середніх обрано такий критерій: {t_res['test_name']}.\n")

        lines.append("6. Результати застосування двовибіркового t-критерію:")
        lines.append(f"   • Статистика t = {t_res['t_stat']:.4f}, число ступенів вільності ν = {t_res['df']}")
        lines.append(f"   • Критичне значення tкр = ±{t_res['t_crit']:.4f} (за α = {alpha})")
        lines.append(f"   • p-значення = {t_res['p_value']:.4f}")
        lines.append(f"   • {t_res['conclusion']}\n")

        lines.append("7. Результати застосування рангового критерію (суми рангів Вілкоксона / Манна–Уїтні):")
        lines.append(f"   • Обсяг спільної вибірки: N = N1 + N2 = {w_res['n_total']}")
        lines.append(f"   • Суми рангів: W1 = {w_res['w1']:.1f}, W2 = {w_res['w2']:.1f} (W1 + W2 = {w_res['w1']+w_res['w2']:.1f} = N(N+1)/2)")
        lines.append(f"   • Асимптотична оцінка: E{{W1}} = {w_res['e_w1']:.1f}, D{{W1}} = {w_res['d_w1']:.2f}")
        lines.append(f"   • Стандартизована статистика: u = {w_res['u_z']:.4f}, uкр = ±{w_res['u_crit']:.4f}")
        lines.append(f"   • p-значення = {w_res['p_value_norm']:.4f}")
        lines.append(f"   • Еквівалентна статистика Манна–Уїтні: U1 = {w_res['u1']:.1f}, U2 = {w_res['u2']:.1f}, U = {w_res['u_stat']:.1f}")
        lines.append(f"   • {w_res['conclusion']}\n")

        lines.append("8. Порівняння результатів t-критерію та рангового критерію")
        lines.extend((agreement, recommendation))
        lines.append("\n9. Чи відрізняються оцінки обслуговування у двох вікових групах?")
        lines.append(answer)
        lines.append("\n--------------------------------------------------------------------------------")
        lines.append("РОЗДІЛ 4. ВИСНОВКИ\n")
        lines.append("1. Що таке незалежні вибірки:")
        lines.append("   Незалежні вибірки формуються зі спостережень над різними, не пов'язаними між собою")
        lines.append("   об'єктами. Значення одного елемента у вибірці 1 жодним чином не обумовлює і не впливає")
        lines.append("   на значення елементів у вибірці 2. На відміну від залежних (парних) вибірок, незалежні")
        lines.append("   вибірки не вимагають рівності обсягів (N1 може відрізнятися від N2).\n")
        lines.append("2. Параметричні та непараметричні критерії:")
        lines.append("   • Двовибірковий t-критерій Стьюдента (і з поправкою Велча) є параметричним критерієм.")
        lines.append("     Він порівнює математичні сподівання (середні) і спирається на жорстке припущення про")
        lines.append("     нормальний розподіл генеральних сукупностей та вимагає перевірки рівності дисперсій.")
        lines.append("   • Критерій суми рангів Вілкоксона та критерій Манна–Уїтні є непараметричними критеріями.")
        lines.append("     Вони перевіряють гіпотезу про відсутність систематичного зсуву між розподілами,")
        lines.append("     оперують рангами елементів і не вимагають нормальності чи рівності дисперсій.\n")
        lines.append("3. Коли на практиці віддавати перевагу тим чи іншим критеріям:")
        lines.append("   • Параметричному t-критерію віддають перевагу, якщо обидві вибірки відповідають")
        lines.append("     нормальному закону розподілу, дані виміряні у кількісній шкалі і відсутні грубі викиди,")
        lines.append("     оскільки в таких умовах він має найвищу статистичну потужність.")
        lines.append("   • Непараметричним ранговим критеріям (Вілкоксона / Манна–Уїтні) слід віддавати перевагу,")
        lines.append("     якщо припущення про нормальність порушено, обсяги вибірок малі, присутні сильні викиди")
        lines.append("     або дані представлені в порядковій (бальній) шкалі.")
        lines.append("================================================================================")
        
        full_text = "\n".join(lines)
        self.report_text.delete("1.0", tk.END)
        self.report_text.insert(tk.END, full_text)

    def copy_tab14(self):
        items = self.tab14_tree.get_children()
        if not items: return
        tsv_lines = ["№\tЗначення (x)\tВибірка\tРанг r_i\tr(x_1,i)\tr(x_2,i)"]
        for item in items:
            vals = self.tab14_tree.item(item, "values")
            tsv_lines.append("\t".join(str(v) for v in vals))
        tsv_text = "\n".join(tsv_lines)
        self.root.clipboard_clear()
        self.root.clipboard_append(tsv_text)
        messagebox.showinfo("Скопійовано", "Таблицю 14 скопійовано. Стовпці розділено табуляцією для вставлення у Word або Excel.")

    def copy_full_report(self):
        text = self.report_text.get("1.0", tk.END).strip()
        if not text:
            messagebox.showwarning("Увага", "Спочатку завантажте дані.")
            return
        self.root.clipboard_clear()
        self.root.clipboard_append(text)
        messagebox.showinfo("Скопійовано", "Звіт скопійовано до буфера обміну.")
