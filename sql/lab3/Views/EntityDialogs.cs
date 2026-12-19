using System;
using System.Collections.Generic;
using System.Linq;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;
using lab3.Models;

namespace lab3.Views;

public class ClientDialog : Window {
    public ClientModel Result { get; }

    public ClientDialog(ClientModel? existing = null) {
        Title = existing == null ? "Додати клієнта" : $"Редагувати клієнта #{existing.Id}";
        Width = 420;
        SizeToContent = SizeToContent.Height;
        WindowStartupLocation = WindowStartupLocation.CenterOwner;
        CanResize = false;
        RequestedThemeVariant = Avalonia.Styling.ThemeVariant.Dark;

        Result = existing == null ? new ClientModel() : new ClientModel {
            Id = existing.Id,
            Name = existing.Name,
            ClientType = existing.ClientType,
            TaxId = existing.TaxId,
            Activity = existing.Activity,
            Address = existing.Address,
            Phone = existing.Phone
        };

        var nameBox = new TextBox { Text = Result.Name, Watermark = "ПІБ або назва організації" };
        var typeBox = new ComboBox {
            ItemsSource = new[] { "Фізична особа", "Юридична особа" },
            SelectedItem = string.IsNullOrEmpty(Result.ClientType) ? "Фізична особа" : Result.ClientType,
            HorizontalAlignment = HorizontalAlignment.Stretch
        };
        var taxBox = new TextBox { Text = Result.TaxId, Watermark = "РНОКПП / ЄДРПОУ" };
        var activityBox = new TextBox { Text = Result.Activity, Watermark = "Вид діяльності" };
        var addressBox = new TextBox { Text = Result.Address, Watermark = "Адреса" };
        var phoneBox = new TextBox { Text = Result.Phone, Watermark = "Телефон" };

        var saveBtn = new Button { Content = "Зберегти", Background = SolidColorBrush.Parse("#0E639C") };
        var cancelBtn = new Button { Content = "Скасувати" };

        saveBtn.Click += (_, _) => {
            if (string.IsNullOrWhiteSpace(nameBox.Text)) return;
            Result.Name = nameBox.Text.Trim();
            Result.ClientType = typeBox.SelectedItem?.ToString() ?? "Фізична особа";
            Result.TaxId = taxBox.Text?.Trim() ?? "";
            Result.Activity = activityBox.Text?.Trim() ?? "";
            Result.Address = addressBox.Text?.Trim() ?? "";
            Result.Phone = phoneBox.Text?.Trim() ?? "";
            Close(true);
        };
        cancelBtn.Click += (_, _) => Close(false);

        Content = new StackPanel {
            Margin = new Thickness(16),
            Spacing = 10,
            Children = {
                new TextBlock { Text = "Назва / ПІБ:" }, nameBox,
                new TextBlock { Text = "Тип клієнта:" }, typeBox,
                new TextBlock { Text = "РНОКПП / ЄДРПОУ:" }, taxBox,
                new TextBlock { Text = "Вид діяльності:" }, activityBox,
                new TextBlock { Text = "Адреса:" }, addressBox,
                new TextBlock { Text = "Телефон:" }, phoneBox,
                new StackPanel {
                    Orientation = Orientation.Horizontal,
                    HorizontalAlignment = HorizontalAlignment.Right,
                    Spacing = 8,
                    Margin = new Thickness(0, 8, 0, 0),
                    Children = { cancelBtn, saveBtn }
                }
            }
        };
    }
}

public class ServiceDialog : Window {
    public ServiceModel Result { get; }

    public ServiceDialog(ServiceModel? existing = null) {
        Title = existing == null ? "Додати послугу" : $"Редагувати послугу #{existing.Id}";
        Width = 420;
        SizeToContent = SizeToContent.Height;
        WindowStartupLocation = WindowStartupLocation.CenterOwner;
        CanResize = false;
        RequestedThemeVariant = Avalonia.Styling.ThemeVariant.Dark;

        Result = existing == null ? new ServiceModel() : new ServiceModel {
            Id = existing.Id,
            Title = existing.Title,
            Category = existing.Category,
            BasePrice = existing.BasePrice,
            Description = existing.Description
        };

        var titleBox = new TextBox { Text = Result.Title, Watermark = "Назва послуги" };
        var catBox = new TextBox { Text = Result.Category, Watermark = "Категорія" };
        var priceBox = new TextBox { Text = Result.BasePrice.ToString(), Watermark = "Базова ціна" };
        var descBox = new TextBox { Text = Result.Description, Watermark = "Опис послуги" };

        var saveBtn = new Button { Content = "Зберегти", Background = SolidColorBrush.Parse("#0E639C") };
        var cancelBtn = new Button { Content = "Скасувати" };

        saveBtn.Click += (_, _) => {
            if (string.IsNullOrWhiteSpace(titleBox.Text)) return;
            decimal.TryParse(priceBox.Text, out var price);
            Result.Title = titleBox.Text.Trim();
            Result.Category = catBox.Text?.Trim() ?? "";
            Result.BasePrice = price;
            Result.Description = descBox.Text?.Trim() ?? "";
            Close(true);
        };
        cancelBtn.Click += (_, _) => Close(false);

        Content = new StackPanel {
            Margin = new Thickness(16),
            Spacing = 10,
            Children = {
                new TextBlock { Text = "Назва послуги:" }, titleBox,
                new TextBlock { Text = "Категорія:" }, catBox,
                new TextBlock { Text = "Базова вартість (грн):" }, priceBox,
                new TextBlock { Text = "Опис:" }, descBox,
                new StackPanel {
                    Orientation = Orientation.Horizontal,
                    HorizontalAlignment = HorizontalAlignment.Right,
                    Spacing = 8,
                    Margin = new Thickness(0, 8, 0, 0),
                    Children = { cancelBtn, saveBtn }
                }
            }
        };
    }
}

public class NotaryDialog : Window {
    public NotaryModel Result { get; }

    public NotaryDialog(NotaryModel? existing = null) {
        Title = existing == null ? "Додати нотаріуса" : $"Редагувати нотаріуса #{existing.Id}";
        Width = 420;
        SizeToContent = SizeToContent.Height;
        WindowStartupLocation = WindowStartupLocation.CenterOwner;
        CanResize = false;
        RequestedThemeVariant = Avalonia.Styling.ThemeVariant.Dark;

        Result = existing == null ? new NotaryModel() : new NotaryModel {
            Id = existing.Id,
            FullName = existing.FullName,
            LicenseNumber = existing.LicenseNumber,
            Specialization = existing.Specialization,
            Phone = existing.Phone,
            Status = existing.Status
        };

        var nameBox = new TextBox { Text = Result.FullName, Watermark = "ПІБ нотаріуса" };
        var licBox = new TextBox { Text = Result.LicenseNumber, Watermark = "Номер свідоцтва" };
        var specBox = new TextBox { Text = Result.Specialization, Watermark = "Спеціалізація" };
        var phoneBox = new TextBox { Text = Result.Phone, Watermark = "Телефон" };
        var statusBox = new ComboBox {
            ItemsSource = new[] { "Активний", "У відпустці", "Звільнений" },
            SelectedItem = string.IsNullOrEmpty(Result.Status) ? "Активний" : Result.Status,
            HorizontalAlignment = HorizontalAlignment.Stretch
        };

        var saveBtn = new Button { Content = "Зберегти", Background = SolidColorBrush.Parse("#0E639C") };
        var cancelBtn = new Button { Content = "Скасувати" };

        saveBtn.Click += (_, _) => {
            if (string.IsNullOrWhiteSpace(nameBox.Text)) return;
            Result.FullName = nameBox.Text.Trim();
            Result.LicenseNumber = licBox.Text?.Trim() ?? "";
            Result.Specialization = specBox.Text?.Trim() ?? "";
            Result.Phone = phoneBox.Text?.Trim() ?? "";
            Result.Status = statusBox.SelectedItem?.ToString() ?? "Активний";
            Close(true);
        };
        cancelBtn.Click += (_, _) => Close(false);

        Content = new StackPanel {
            Margin = new Thickness(16),
            Spacing = 10,
            Children = {
                new TextBlock { Text = "ПІБ нотаріуса:" }, nameBox,
                new TextBlock { Text = "Номер свідоцтва:" }, licBox,
                new TextBlock { Text = "Спеціалізація:" }, specBox,
                new TextBlock { Text = "Телефон:" }, phoneBox,
                new TextBlock { Text = "Статус:" }, statusBox,
                new StackPanel {
                    Orientation = Orientation.Horizontal,
                    HorizontalAlignment = HorizontalAlignment.Right,
                    Spacing = 8,
                    Margin = new Thickness(0, 8, 0, 0),
                    Children = { cancelBtn, saveBtn }
                }
            }
        };
    }
}

public class DealDialog : Window {
    public DealModel Result { get; }
    public string InitialDocs { get; private set; } = "";

    public DealDialog(IEnumerable<ClientModel> clients, IEnumerable<ServiceModel> services, IEnumerable<NotaryModel> notaries, DealModel? existing = null) {
        Title = existing == null ? "Оформити нову угоду" : $"Редагувати угоду #{existing.Id}";
        Width = 450;
        SizeToContent = SizeToContent.Height;
        WindowStartupLocation = WindowStartupLocation.CenterOwner;
        CanResize = false;
        RequestedThemeVariant = Avalonia.Styling.ThemeVariant.Dark;

        var clientList = clients.ToList();
        var serviceList = services.ToList();
        var notaryList = notaries.ToList();

        Result = existing == null ? new DealModel() : new DealModel {
            Id = existing.Id,
            ClientId = existing.ClientId,
            ClientName = existing.ClientName,
            ServiceId = existing.ServiceId,
            ServiceTitle = existing.ServiceTitle,
            NotaryId = existing.NotaryId,
            NotaryName = existing.NotaryName,
            Amount = existing.Amount,
            Commission = existing.Commission,
            Status = existing.Status,
            CreatedAt = existing.CreatedAt,
            Description = existing.Description
        };

        var clientBox = new ComboBox {
            ItemsSource = clientList,
            SelectedItem = clientList.FirstOrDefault(c => c.Id == Result.ClientId) ?? clientList.FirstOrDefault(),
            HorizontalAlignment = HorizontalAlignment.Stretch
        };
        var serviceBox = new ComboBox {
            ItemsSource = serviceList,
            SelectedItem = serviceList.FirstOrDefault(s => s.Id == Result.ServiceId) ?? serviceList.FirstOrDefault(),
            HorizontalAlignment = HorizontalAlignment.Stretch
        };
        var notaryBox = new ComboBox {
            ItemsSource = notaryList,
            SelectedItem = notaryList.FirstOrDefault(n => n.Id == Result.NotaryId) ?? notaryList.FirstOrDefault(),
            HorizontalAlignment = HorizontalAlignment.Stretch
        };

        var amountBox = new TextBox { Text = Result.Amount.ToString(), Watermark = "Сума угоди" };
        var commBox = new TextBox {
            Text = existing == null && serviceBox.SelectedItem is ServiceModel firstSvc ? firstSvc.BasePrice.ToString() : Result.Commission.ToString(),
            Watermark = "Комісійні"
        };

        serviceBox.SelectionChanged += (_, _) => {
            if (existing == null && serviceBox.SelectedItem is ServiceModel s) {
                commBox.Text = s.BasePrice.ToString();
            }
        };

        var statusBox = new ComboBox {
            ItemsSource = new[] { "Прийнято в роботу", "Перевірка документів", "Очікує підпису", "Завершено", "Скасовано" },
            SelectedItem = string.IsNullOrEmpty(Result.Status) ? "Прийнято в роботу" : Result.Status,
            HorizontalAlignment = HorizontalAlignment.Stretch
        };

        var descBox = new TextBox { Text = Result.Description, Watermark = "Опис угоди" };
        var docsBox = new TextBox { Text = "Паспорт, РНОКПП", Watermark = "Документи через кому" };

        var panel = new StackPanel {
            Margin = new Thickness(16),
            Spacing = 8,
            Children = {
                new TextBlock { Text = "Клієнт:" }, clientBox,
                new TextBlock { Text = "Послуга:" }, serviceBox,
                new TextBlock { Text = "Нотаріус:" }, notaryBox,
                new TextBlock { Text = "Сума угоди (грн):" }, amountBox,
                new TextBlock { Text = "Комісійні контори (грн):" }, commBox,
                new TextBlock { Text = "Статус:" }, statusBox,
                new TextBlock { Text = "Опис угоди:" }, descBox
            }
        };

        if (existing == null) {
            panel.Children.Add(new TextBlock { Text = "Початковий пакет документів (через кому):" });
            panel.Children.Add(docsBox);
        }

        var saveBtn = new Button { Content = "Зберегти", Background = SolidColorBrush.Parse("#0E639C") };
        var cancelBtn = new Button { Content = "Скасувати" };

        saveBtn.Click += (_, _) => {
            if (clientBox.SelectedItem is not ClientModel c ||
                serviceBox.SelectedItem is not ServiceModel s ||
                notaryBox.SelectedItem is not NotaryModel n) return;

            decimal.TryParse(amountBox.Text, out var amount);
            decimal.TryParse(commBox.Text, out var comm);

            Result.ClientId = c.Id;
            Result.ClientName = c.Name;
            Result.ServiceId = s.Id;
            Result.ServiceTitle = s.Title;
            Result.NotaryId = n.Id;
            Result.NotaryName = n.FullName;
            Result.Amount = amount;
            Result.Commission = comm;
            Result.Status = statusBox.SelectedItem?.ToString() ?? "Прийнято в роботу";
            Result.Description = descBox.Text?.Trim() ?? "";
            InitialDocs = docsBox.Text ?? "";
            Close(true);
        };
        cancelBtn.Click += (_, _) => Close(false);

        panel.Children.Add(new StackPanel {
            Orientation = Orientation.Horizontal,
            HorizontalAlignment = HorizontalAlignment.Right,
            Spacing = 8,
            Margin = new Thickness(0, 8, 0, 0),
            Children = { cancelBtn, saveBtn }
        });

        Content = panel;
    }
}
