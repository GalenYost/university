using System.Collections.Generic;
using System.Linq;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;

namespace lab3.Views;

public class DialogField {
    public string Key { get; set; } = "";
    public string Label { get; set; } = "";
    public string Value { get; set; } = "";
    public List<object>? Options { get; set; }
    public object? SelectedOption { get; set; }
}

public class RecordDialogWindow : Window {
    private readonly Dictionary<string, Control> _inputs = new();

    public RecordDialogWindow(string title, List<DialogField> fields) {
        Title = title;
        Width = 440;
        SizeToContent = SizeToContent.Height;
        WindowStartupLocation = WindowStartupLocation.CenterOwner;
        CanResize = false;

        var root = new StackPanel {
            Margin = new Thickness(16),
            Spacing = 10
        };

        foreach (var field in fields) {
            root.Children.Add(new TextBlock {
                Text = field.Label,
                FontWeight = FontWeight.SemiBold
            });

            if (field.Options != null) {
                var combo = new ComboBox {
                    ItemsSource = field.Options,
                    SelectedItem = field.SelectedOption ?? field.Options.FirstOrDefault(),
                    HorizontalAlignment = HorizontalAlignment.Stretch
                };
                _inputs[field.Key] = combo;
                root.Children.Add(combo);
            } else {
                var box = new TextBox {
                    Text = field.Value
                };
                _inputs[field.Key] = box;
                root.Children.Add(box);
            }
        }

        var buttonsPanel = new StackPanel {
            Orientation = Orientation.Horizontal,
            HorizontalAlignment = HorizontalAlignment.Right,
            Spacing = 8,
            Margin = new Thickness(0, 10, 0, 0)
        };

        var cancelBtn = new Button { Content = "Скасувати" };
        cancelBtn.Click += (_, _) => Close(false);

        var saveBtn = new Button {
            Content = "Зберегти",
            Background = Brush.Parse("#2E6B3E")
        };
        saveBtn.Click += (_, _) => Close(true);

        buttonsPanel.Children.Add(cancelBtn);
        buttonsPanel.Children.Add(saveBtn);
        root.Children.Add(buttonsPanel);

        Content = root;
    }

    public string GetText(string key) {
        if (_inputs.TryGetValue(key, out var ctrl) && ctrl is TextBox tb) {
            return tb.Text ?? "";
        }
        return "";
    }

    public T? GetSelected<T>(string key) where T : class {
        if (_inputs.TryGetValue(key, out var ctrl) && ctrl is ComboBox cb) {
            return cb.SelectedItem as T;
        }
        return null;
    }
}
