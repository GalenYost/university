using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading.Tasks;
using lab3.Models;
using lab3.Services;

namespace lab3.ViewModels;

public class MainWindowViewModel : INotifyPropertyChanged {
    public RedisService Redis { get; }

    public ObservableCollection<DealModel> Deals { get; } = new();
    public ObservableCollection<ClientModel> Clients { get; } = new();
    public ObservableCollection<ServiceModel> Services { get; } = new();
    public ObservableCollection<NotaryModel> Notaries { get; } = new();
    public ObservableCollection<string> SelectedDealHistory { get; } = new();
    public ObservableCollection<string> SelectedDealDocs { get; } = new();

    public List<string> DealStatuses { get; } = new() {
        "Прийнято в роботу",
        "Перевірка документів",
        "Очікує підпису",
        "Завершено",
        "Скасовано"
    };

    public List<string> ClientTypes { get; } = new() {
        "Фізична особа",
        "Юридична особа"
    };

    public List<string> NotaryStatuses { get; } = new() {
        "Активний",
        "У відпустці",
        "Призупинено"
    };

    private string _statusMessage = "Підключення до Redis...";
    public string StatusMessage {
        get => _statusMessage;
        set { _statusMessage = value; OnPropertyChanged(); }
    }

    private DealModel? _selectedDeal;
    public DealModel? SelectedDeal {
        get => _selectedDeal;
        set {
            _selectedDeal = value;
            OnPropertyChanged();
            if (value != null) {
                _ = LoadDealDetailsAsync(value.Id);
            } else {
                SelectedDealHistory.Clear();
                SelectedDealDocs.Clear();
            }
        }
    }

    public MainWindowViewModel() {
        Redis = new RedisService();
        _ = InitializeAsync();
    }

    public async Task InitializeAsync() {
        try {
            await Redis.SeedInitialDataIfEmptyAsync();
            await RefreshAllAsync();
            StatusMessage = "Підключено до Redis (localhost:6379)";
        } catch (Exception ex) {
            StatusMessage = $"Помилка Redis: {ex.Message}";
        }
    }

    public async Task RefreshAllAsync() {
        var clients = await Redis.GetAllClientsAsync();
        Clients.Clear();
        foreach (var c in clients) Clients.Add(c);

        var services = await Redis.GetAllServicesAsync();
        Services.Clear();
        foreach (var s in services) Services.Add(s);

        var notaries = await Redis.GetAllNotariesAsync();
        Notaries.Clear();
        foreach (var n in notaries) Notaries.Add(n);

        var selectedId = SelectedDeal?.Id;
        var deals = await Redis.GetAllDealsAsync();
        Deals.Clear();
        foreach (var d in deals) Deals.Add(d);

        SelectedDeal = Deals.FirstOrDefault(d => d.Id == selectedId) ?? Deals.FirstOrDefault();
    }

    public async Task LoadDealDetailsAsync(string dealId) {
        var history = await Redis.GetDealHistoryAsync(dealId);
        SelectedDealHistory.Clear();
        foreach (var item in history) SelectedDealHistory.Add(item);

        var docs = await Redis.GetDealDocsAsync(dealId);
        SelectedDealDocs.Clear();
        foreach (var doc in docs) SelectedDealDocs.Add(doc);
    }

    public event PropertyChangedEventHandler? PropertyChanged;

    protected void OnPropertyChanged([CallerMemberName] string? name = null) {
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
    }
}
