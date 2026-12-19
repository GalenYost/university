using System;
using System.Collections.Generic;
using System.Linq;
using Avalonia.Controls;
using Avalonia.Data;
using Avalonia.Interactivity;
using lab3.Models;
using lab3.ViewModels;

namespace lab3.Views;

public partial class MainWindow : Window {
    private MainWindowViewModel Vm => (MainWindowViewModel)DataContext!;

    public MainWindow() {
        InitializeComponent();
    }

    private async void OnAddDealClick(object? sender, RoutedEventArgs e) {
        if (!Vm.Clients.Any() || !Vm.Services.Any() || !Vm.Notaries.Any()) return;

        var fields = new List<DialogField> {
            new() { Key = "client", Label = "Клієнт", Options = Vm.Clients.Cast<object>().ToList() },
            new() { Key = "service", Label = "Послуга", Options = Vm.Services.Cast<object>().ToList() },
            new() { Key = "notary", Label = "Нотаріус", Options = Vm.Notaries.Cast<object>().ToList() },
            new() { Key = "amount", Label = "Сума угоди", Value = "0" },
            new() { Key = "commission", Label = "Комісійні (дохід)", Value = Vm.Services.First().BasePrice.ToString() },
            new() { Key = "docs", Label = "Документи (через кому)", Value = "Паспорт, РНОКПП" },
            new() { Key = "desc", Label = "Опис угоди", Value = "" }
        };

        var dialog = new RecordDialogWindow("Нова угода", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            var client = dialog.GetSelected<ClientModel>("client")!;
            var service = dialog.GetSelected<ServiceModel>("service")!;
            var notary = dialog.GetSelected<NotaryModel>("notary")!;
            decimal.TryParse(dialog.GetText("amount"), out var amount);
            decimal.TryParse(dialog.GetText("commission"), out var commission);
            var docs = dialog.GetText("docs").Split(',', StringSplitOptions.RemoveEmptyEntries);

            await Vm.Redis.AddDealAsync(new DealModel {
                ClientId = client.Id,
                ClientName = client.Name,
                ServiceId = service.Id,
                ServiceTitle = service.Title,
                NotaryId = notary.Id,
                NotaryName = notary.FullName,
                Amount = amount,
                Commission = commission,
                Status = "Прийнято в роботу",
                Description = dialog.GetText("desc")
            }, docs);

            await Vm.RefreshAllAsync();
            Vm.StatusMessage = "Угоду додано";
        }
    }

    private async void OnEditDealClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not DealModel deal) return;

        var currentDocs = await Vm.Redis.GetDealDocsAsync(deal.Id);
        var fields = new List<DialogField> {
            new() { Key = "client", Label = "Клієнт", Options = Vm.Clients.Cast<object>().ToList(), SelectedOption = Vm.Clients.FirstOrDefault(c => c.Id == deal.ClientId) },
            new() { Key = "service", Label = "Послуга", Options = Vm.Services.Cast<object>().ToList(), SelectedOption = Vm.Services.FirstOrDefault(s => s.Id == deal.ServiceId) },
            new() { Key = "notary", Label = "Нотаріус", Options = Vm.Notaries.Cast<object>().ToList(), SelectedOption = Vm.Notaries.FirstOrDefault(n => n.Id == deal.NotaryId) },
            new() { Key = "status", Label = "Статус", Options = Vm.DealStatuses.Cast<object>().ToList(), SelectedOption = deal.Status },
            new() { Key = "amount", Label = "Сума угоди", Value = deal.Amount.ToString() },
            new() { Key = "commission", Label = "Комісійні (дохід)", Value = deal.Commission.ToString() },
            new() { Key = "docs", Label = "Документи (через кому)", Value = string.Join(", ", currentDocs) },
            new() { Key = "desc", Label = "Опис угоди", Value = deal.Description }
        };

        var dialog = new RecordDialogWindow($"Редагування угоди #{deal.Id}", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            var oldStatus = deal.Status;
            var client = dialog.GetSelected<ClientModel>("client");
            var service = dialog.GetSelected<ServiceModel>("service");
            var notary = dialog.GetSelected<NotaryModel>("notary");

            if (client != null) { deal.ClientId = client.Id; deal.ClientName = client.Name; }
            if (service != null) { deal.ServiceId = service.Id; deal.ServiceTitle = service.Title; }
            if (notary != null) { deal.NotaryId = notary.Id; deal.NotaryName = notary.FullName; }

            deal.Status = dialog.GetSelected<string>("status") ?? deal.Status;
            decimal.TryParse(dialog.GetText("amount"), out var amount);
            decimal.TryParse(dialog.GetText("commission"), out var commission);
            deal.Amount = amount;
            deal.Commission = commission;
            deal.Description = dialog.GetText("desc");

            var docs = dialog.GetText("docs").Split(',', StringSplitOptions.RemoveEmptyEntries);
            await Vm.Redis.UpdateDealAsync(deal, oldStatus, docs);
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = $"Угоду #{deal.Id} оновлено";
        }
    }

    private async void OnDeleteDealClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not DealModel deal) return;
        await Vm.Redis.DeleteDealAsync(deal.Id);
        await Vm.RefreshAllAsync();
        Vm.StatusMessage = $"Угоду #{deal.Id} видалено";
    }

    private async void OnAddClientClick(object? sender, RoutedEventArgs e) {
        var fields = new List<DialogField> {
            new() { Key = "name", Label = "ПІБ або Назва організації" },
            new() { Key = "type", Label = "Тип клієнта", Options = Vm.ClientTypes.Cast<object>().ToList() },
            new() { Key = "taxId", Label = "РНОКПП / ЄДРПОУ" },
            new() { Key = "activity", Label = "Вид діяльності" },
            new() { Key = "address", Label = "Адреса" },
            new() { Key = "phone", Label = "Телефон" }
        };

        var dialog = new RecordDialogWindow("Новий клієнт", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            await Vm.Redis.AddClientAsync(new ClientModel {
                Name = dialog.GetText("name"),
                ClientType = dialog.GetSelected<string>("type") ?? "Фізична особа",
                TaxId = dialog.GetText("taxId"),
                Activity = dialog.GetText("activity"),
                Address = dialog.GetText("address"),
                Phone = dialog.GetText("phone")
            });
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = "Клієнта додано";
        }
    }

    private async void OnEditClientClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not ClientModel client) return;

        var fields = new List<DialogField> {
            new() { Key = "name", Label = "ПІБ або Назва організації", Value = client.Name },
            new() { Key = "type", Label = "Тип клієнта", Options = Vm.ClientTypes.Cast<object>().ToList(), SelectedOption = client.ClientType },
            new() { Key = "taxId", Label = "РНОКПП / ЄДРПОУ", Value = client.TaxId },
            new() { Key = "activity", Label = "Вид діяльності", Value = client.Activity },
            new() { Key = "address", Label = "Адреса", Value = client.Address },
            new() { Key = "phone", Label = "Телефон", Value = client.Phone }
        };

        var dialog = new RecordDialogWindow($"Редагування клієнта #{client.Id}", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            client.Name = dialog.GetText("name");
            client.ClientType = dialog.GetSelected<string>("type") ?? client.ClientType;
            client.TaxId = dialog.GetText("taxId");
            client.Activity = dialog.GetText("activity");
            client.Address = dialog.GetText("address");
            client.Phone = dialog.GetText("phone");

            await Vm.Redis.UpdateClientAsync(client);
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = $"Клієнта #{client.Id} оновлено";
        }
    }

    private async void OnDeleteClientClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not ClientModel client) return;
        await Vm.Redis.DeleteClientAsync(client.Id);
        await Vm.RefreshAllAsync();
        Vm.StatusMessage = $"Клієнта #{client.Id} видалено";
    }

    private async void OnAddServiceClick(object? sender, RoutedEventArgs e) {
        var fields = new List<DialogField> {
            new() { Key = "title", Label = "Назва послуги" },
            new() { Key = "category", Label = "Категорія" },
            new() { Key = "price", Label = "Базова ціна (грн)", Value = "0" },
            new() { Key = "desc", Label = "Опис послуги" }
        };

        var dialog = new RecordDialogWindow("Нова послуга", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            decimal.TryParse(dialog.GetText("price"), out var price);
            await Vm.Redis.AddServiceAsync(new ServiceModel {
                Title = dialog.GetText("title"),
                Category = dialog.GetText("category"),
                BasePrice = price,
                Description = dialog.GetText("desc")
            });
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = "Послугу додано";
        }
    }

    private async void OnEditServiceClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not ServiceModel service) return;

        var fields = new List<DialogField> {
            new() { Key = "title", Label = "Назва послуги", Value = service.Title },
            new() { Key = "category", Label = "Категорія", Value = service.Category },
            new() { Key = "price", Label = "Базова ціна (грн)", Value = service.BasePrice.ToString() },
            new() { Key = "desc", Label = "Опис послуги", Value = service.Description }
        };

        var dialog = new RecordDialogWindow($"Редагування послуги #{service.Id}", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            decimal.TryParse(dialog.GetText("price"), out var price);
            service.Title = dialog.GetText("title");
            service.Category = dialog.GetText("category");
            service.BasePrice = price;
            service.Description = dialog.GetText("desc");

            await Vm.Redis.UpdateServiceAsync(service);
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = $"Послугу #{service.Id} оновлено";
        }
    }

    private async void OnDeleteServiceClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not ServiceModel service) return;
        await Vm.Redis.DeleteServiceAsync(service.Id);
        await Vm.RefreshAllAsync();
        Vm.StatusMessage = $"Послугу #{service.Id} видалено";
    }

    private async void OnAddNotaryClick(object? sender, RoutedEventArgs e) {
        var fields = new List<DialogField> {
            new() { Key = "name", Label = "ПІБ нотаріуса" },
            new() { Key = "license", Label = "Номер свідоцтва" },
            new() { Key = "spec", Label = "Спеціалізація" },
            new() { Key = "phone", Label = "Телефон" },
            new() { Key = "status", Label = "Статус", Options = Vm.NotaryStatuses.Cast<object>().ToList() }
        };

        var dialog = new RecordDialogWindow("Новий нотаріус", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            await Vm.Redis.AddNotaryAsync(new NotaryModel {
                FullName = dialog.GetText("name"),
                LicenseNumber = dialog.GetText("license"),
                Specialization = dialog.GetText("spec"),
                Phone = dialog.GetText("phone"),
                Status = dialog.GetSelected<string>("status") ?? "Активний"
            });
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = "Нотаріуса додано";
        }
    }

    private async void OnEditNotaryClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not NotaryModel notary) return;

        var fields = new List<DialogField> {
            new() { Key = "name", Label = "ПІБ нотаріуса", Value = notary.FullName },
            new() { Key = "license", Label = "Номер свідоцтва", Value = notary.LicenseNumber },
            new() { Key = "spec", Label = "Спеціалізація", Value = notary.Specialization },
            new() { Key = "phone", Label = "Телефон", Value = notary.Phone },
            new() { Key = "status", Label = "Статус", Options = Vm.NotaryStatuses.Cast<object>().ToList(), SelectedOption = notary.Status }
        };

        var dialog = new RecordDialogWindow($"Редагування нотаріуса #{notary.Id}", fields);
        if (await dialog.ShowDialog<bool>(this)) {
            notary.FullName = dialog.GetText("name");
            notary.LicenseNumber = dialog.GetText("license");
            notary.Specialization = dialog.GetText("spec");
            notary.Phone = dialog.GetText("phone");
            notary.Status = dialog.GetSelected<string>("status") ?? notary.Status;

            await Vm.Redis.UpdateNotaryAsync(notary);
            await Vm.RefreshAllAsync();
            Vm.StatusMessage = $"Дані нотаріуса #{notary.Id} оновлено";
        }
    }

    private async void OnDeleteNotaryClick(object? sender, RoutedEventArgs e) {
        if ((sender as Button)?.Tag is not NotaryModel notary) return;
        await Vm.Redis.DeleteNotaryAsync(notary.Id);
        await Vm.RefreshAllAsync();
        Vm.StatusMessage = $"Нотаріуса #{notary.Id} видалено";
    }

    private void OnQuerySelectionChanged(object? sender, SelectionChangedEventArgs e) {
        if (QuerySelector == null || QueryParamBox == null || QueryHintText == null) return;

        switch (QuerySelector.SelectedIndex) {
            case 0:
                QueryParamBox.IsEnabled = true;
                QueryParamBox.Text = "Завершено";
                QueryHintText.Text = "Параметр: статус угоди (наприклад: Завершено, Очікує, Прийнято)";
                break;
            case 1:
                QueryParamBox.IsEnabled = true;
                QueryParamBox.Text = "2000";
                QueryHintText.Text = "Параметр: мінімальна базова вартість послуги (грн)";
                break;
            case 2:
                QueryParamBox.IsEnabled = true;
                QueryParamBox.Text = "Мельник";
                QueryHintText.Text = "Параметр: прізвище нотаріуса або його ID";
                break;
            case 3:
                QueryParamBox.IsEnabled = true;
                QueryParamBox.Text = "1000";
                QueryHintText.Text = "Параметр: мінімальна сума незавершеної угоди (грн)";
                break;
            case 4:
                QueryParamBox.IsEnabled = true;
                QueryParamBox.Text = "3";
                QueryHintText.Text = "Параметр: мінімальна кількість прикріплених документів у Redis Set";
                break;
            case 5:
                QueryParamBox.IsEnabled = false;
                QueryParamBox.Text = "";
                QueryHintText.Text = "Агрегація по всіх нотаріусах: підрахунок кількості угод, обороту та комісійних";
                break;
            case 6:
                QueryParamBox.IsEnabled = false;
                QueryParamBox.Text = "";
                QueryHintText.Text = "Об'єднання карток клієнтів та угод: кількість звернень, дохід та остання послуга";
                break;
        }
    }

    private async void OnExecuteQueryClick(object? sender, RoutedEventArgs e) {
        var param = QueryParamBox.Text?.Trim() ?? "";
        (string[] Headers, List<QueryRow> Rows) result;

        switch (QuerySelector.SelectedIndex) {
            case 0:
                result = await Vm.Redis.QueryDealsByStatusAsync(param);
                break;
            case 1:
                decimal.TryParse(param, out var minPrice);
                result = await Vm.Redis.QueryServicesByMinPriceAsync(minPrice);
                break;
            case 2:
                result = await Vm.Redis.QueryDealsByNotaryAsync(param);
                break;
            case 3:
                decimal.TryParse(param, out var minAmount);
                result = await Vm.Redis.QueryActiveHighValueDealsAsync(minAmount);
                break;
            case 4:
                int.TryParse(param, out var minDocs);
                result = await Vm.Redis.QueryDealsWithMinDocsAsync(minDocs);
                break;
            case 5:
                result = await Vm.Redis.QueryNotariesPerformanceAsync();
                break;
            case 6:
                result = await Vm.Redis.QueryClientsFinancialReportAsync();
                break;
            default:
                return;
        }

        QueryResultsGrid.ItemsSource = null;
        QueryResultsGrid.Columns.Clear();

        for (int i = 0; i < result.Headers.Length; i++) {
            QueryResultsGrid.Columns.Add(new DataGridTextColumn {
                Header = result.Headers[i],
                Binding = new Binding($"Col{i + 1}"),
                Width = new DataGridLength(1, DataGridLengthUnitType.Star)
            });
        }

        QueryResultsGrid.ItemsSource = result.Rows;
        Vm.StatusMessage = $"Запит виконано. Знайдено записів: {result.Rows.Count}";
    }
}
