import os
import sys
import tkinter as tk
from .ui import StatsApp

def run():
    root = tk.Tk()
    app = StatsApp(root)
    if len(sys.argv) > 1:
        app.load_data_from_path(sys.argv[1])
    elif os.path.exists("14_1.txt"):
        app.load_data_from_path("14_1.txt")
    root.mainloop()

if __name__ == "__main__":
    run()
