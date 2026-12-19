using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Threading.Tasks;
using lab3.Models;
using StackExchange.Redis;

namespace lab3.Services;

public class RedisService {
    private readonly ConnectionMultiplexer _redis;
    private readonly IDatabase _db;

    public RedisService(string connectionString = "localhost:6379") {
        _redis = ConnectionMultiplexer.Connect(connectionString);
        _db = _redis.GetDatabase();
    }

    public async Task<string> AddClientAsync(ClientModel client) {
        var id = (await _db.StringIncrementAsync("counter:client")).ToString();
        client.Id = id;
        await SaveClientHashAsync(client);
        await _db.SetAddAsync("clients:all", id);
        return id;
    }

    public async Task UpdateClientAsync(ClientModel client) {
        await SaveClientHashAsync(client);
    }

    private async Task SaveClientHashAsync(ClientModel client) {
        await _db.HashSetAsync($"client:{client.Id}", new HashEntry[] {
            new("name", client.Name),
            new("clientType", client.ClientType),
            new("taxId", client.TaxId),
            new("activity", client.Activity),
            new("address", client.Address),
            new("phone", client.Phone)
        });
    }

    public async Task<List<ClientModel>> GetAllClientsAsync() {
        var ids = await _db.SetMembersAsync("clients:all");
        var list = new List<ClientModel>();

        foreach (var id in ids) {
            var hash = await _db.HashGetAllAsync($"client:{id}");
            if (hash.Length == 0) continue;
            var dict = hash.ToDictionary(x => x.Name.ToString(), x => x.Value.ToString());

            list.Add(new ClientModel {
                Id = id!,
                Name = dict.GetValueOrDefault("name", ""),
                ClientType = dict.GetValueOrDefault("clientType", ""),
                TaxId = dict.GetValueOrDefault("taxId", ""),
                Activity = dict.GetValueOrDefault("activity", ""),
                Address = dict.GetValueOrDefault("address", ""),
                Phone = dict.GetValueOrDefault("phone", "")
            });
        }
        return list.OrderBy(c => int.Parse(c.Id)).ToList();
    }

    public async Task DeleteClientAsync(string id) {
        await _db.KeyDeleteAsync($"client:{id}");
        await _db.SetRemoveAsync("clients:all", id);
    }

    public async Task<string> AddNotaryAsync(NotaryModel notary) {
        var id = (await _db.StringIncrementAsync("counter:notary")).ToString();
        notary.Id = id;
        await SaveNotaryHashAsync(notary);
        await _db.SetAddAsync("notaries:all", id);
        return id;
    }

    public async Task UpdateNotaryAsync(NotaryModel notary) {
        await SaveNotaryHashAsync(notary);
    }

    private async Task SaveNotaryHashAsync(NotaryModel notary) {
        await _db.HashSetAsync($"notary:{notary.Id}", new HashEntry[] {
            new("fullName", notary.FullName),
            new("licenseNumber", notary.LicenseNumber),
            new("specialization", notary.Specialization),
            new("phone", notary.Phone),
            new("status", notary.Status)
        });
    }

    public async Task<List<NotaryModel>> GetAllNotariesAsync() {
        var ids = await _db.SetMembersAsync("notaries:all");
        var list = new List<NotaryModel>();

        foreach (var id in ids) {
            var hash = await _db.HashGetAllAsync($"notary:{id}");
            if (hash.Length == 0) continue;
            var dict = hash.ToDictionary(x => x.Name.ToString(), x => x.Value.ToString());

            list.Add(new NotaryModel {
                Id = id!,
                FullName = dict.GetValueOrDefault("fullName", ""),
                LicenseNumber = dict.GetValueOrDefault("licenseNumber", ""),
                Specialization = dict.GetValueOrDefault("specialization", ""),
                Phone = dict.GetValueOrDefault("phone", ""),
                Status = dict.GetValueOrDefault("status", "")
            });
        }
        return list.OrderBy(n => int.Parse(n.Id)).ToList();
    }

    public async Task DeleteNotaryAsync(string id) {
        await _db.KeyDeleteAsync($"notary:{id}");
        await _db.SetRemoveAsync("notaries:all", id);
    }

    public async Task<string> AddServiceAsync(ServiceModel service) {
        var id = (await _db.StringIncrementAsync("counter:service")).ToString();
        service.Id = id;
        await SaveServiceHashAsync(service);
        await _db.SetAddAsync("services:all", id);
        return id;
    }

    public async Task UpdateServiceAsync(ServiceModel service) {
        await SaveServiceHashAsync(service);
    }

    private async Task SaveServiceHashAsync(ServiceModel service) {
        await _db.HashSetAsync($"service:{service.Id}", new HashEntry[] {
            new("title", service.Title),
            new("category", service.Category),
            new("basePrice", service.BasePrice.ToString(CultureInfo.InvariantCulture)),
            new("description", service.Description)
        });
    }

    public async Task<List<ServiceModel>> GetAllServicesAsync() {
        var ids = await _db.SetMembersAsync("services:all");
        var list = new List<ServiceModel>();

        foreach (var id in ids) {
            var hash = await _db.HashGetAllAsync($"service:{id}");
            if (hash.Length == 0) continue;
            var dict = hash.ToDictionary(x => x.Name.ToString(), x => x.Value.ToString());

            decimal.TryParse(dict.GetValueOrDefault("basePrice", "0"), NumberStyles.Any, CultureInfo.InvariantCulture, out var price);

            list.Add(new ServiceModel {
                Id = id!,
                Title = dict.GetValueOrDefault("title", ""),
                Category = dict.GetValueOrDefault("category", ""),
                BasePrice = price,
                Description = dict.GetValueOrDefault("description", "")
            });
        }
        return list.OrderBy(s => int.Parse(s.Id)).ToList();
    }

    public async Task DeleteServiceAsync(string id) {
        await _db.KeyDeleteAsync($"service:{id}");
        await _db.SetRemoveAsync("services:all", id);
    }

    public async Task<string> AddDealAsync(DealModel deal, IEnumerable<string>? attachedDocs = null) {
        var id = (await _db.StringIncrementAsync("counter:deal")).ToString();
        deal.Id = id;
        deal.CreatedAt = DateTime.Now.ToString("yyyy-MM-dd HH:mm");

        await SaveDealHashAsync(deal);
        await _db.SetAddAsync("deals:all", id);
        await _db.ListRightPushAsync($"deal:{id}:history", $"{deal.CreatedAt} | {deal.Status}");

        if (attachedDocs != null) {
            foreach (var doc in attachedDocs.Where(d => !string.IsNullOrWhiteSpace(d))) {
                await _db.SetAddAsync($"deal:{id}:docs", doc.Trim());
            }
        }
        return id;
    }

    public async Task UpdateDealAsync(DealModel deal, string previousStatus, IEnumerable<string>? attachedDocs = null) {
        await SaveDealHashAsync(deal);

        if (previousStatus != deal.Status) {
            await _db.ListRightPushAsync($"deal:{deal.Id}:history", $"{DateTime.Now:yyyy-MM-dd HH:mm} | {deal.Status}");
        }

        if (attachedDocs != null) {
            await _db.KeyDeleteAsync($"deal:{deal.Id}:docs");
            foreach (var doc in attachedDocs.Where(d => !string.IsNullOrWhiteSpace(d))) {
                await _db.SetAddAsync($"deal:{deal.Id}:docs", doc.Trim());
            }
        }
    }

    private async Task SaveDealHashAsync(DealModel deal) {
        await _db.HashSetAsync($"deal:{deal.Id}", new HashEntry[] {
            new("clientId", deal.ClientId),
            new("clientName", deal.ClientName),
            new("serviceId", deal.ServiceId),
            new("serviceTitle", deal.ServiceTitle),
            new("notaryId", deal.NotaryId),
            new("notaryName", deal.NotaryName),
            new("amount", deal.Amount.ToString(CultureInfo.InvariantCulture)),
            new("commission", deal.Commission.ToString(CultureInfo.InvariantCulture)),
            new("status", deal.Status),
            new("createdAt", deal.CreatedAt),
            new("description", deal.Description)
        });
    }

    public async Task DeleteDealAsync(string id) {
        await _db.KeyDeleteAsync($"deal:{id}");
        await _db.KeyDeleteAsync($"deal:{id}:history");
        await _db.KeyDeleteAsync($"deal:{id}:docs");
        await _db.SetRemoveAsync("deals:all", id);
    }

    public async Task AddDealDocumentAsync(string dealId, string docName) {
        if (!string.IsNullOrWhiteSpace(docName)) {
            await _db.SetAddAsync($"deal:{dealId}:docs", docName.Trim());
        }
    }

    public async Task RemoveDealDocumentAsync(string dealId, string docName) {
        await _db.SetRemoveAsync($"deal:{dealId}:docs", docName);
    }

    public async Task<List<DealModel>> GetAllDealsAsync() {
        var ids = await _db.SetMembersAsync("deals:all");
        var list = new List<DealModel>();

        foreach (var id in ids) {
            var hash = await _db.HashGetAllAsync($"deal:{id}");
            if (hash.Length == 0) continue;
            var dict = hash.ToDictionary(x => x.Name.ToString(), x => x.Value.ToString());

            decimal.TryParse(dict.GetValueOrDefault("amount", "0"), NumberStyles.Any, CultureInfo.InvariantCulture, out var amount);
            decimal.TryParse(dict.GetValueOrDefault("commission", "0"), NumberStyles.Any, CultureInfo.InvariantCulture, out var comm);

            list.Add(new DealModel {
                Id = id!,
                ClientId = dict.GetValueOrDefault("clientId", ""),
                ClientName = dict.GetValueOrDefault("clientName", ""),
                ServiceId = dict.GetValueOrDefault("serviceId", ""),
                ServiceTitle = dict.GetValueOrDefault("serviceTitle", ""),
                NotaryId = dict.GetValueOrDefault("notaryId", ""),
                NotaryName = dict.GetValueOrDefault("notaryName", ""),
                Amount = amount,
                Commission = comm,
                Status = dict.GetValueOrDefault("status", ""),
                CreatedAt = dict.GetValueOrDefault("createdAt", ""),
                Description = dict.GetValueOrDefault("description", "")
            });
        }
        return list.OrderByDescending(d => int.Parse(d.Id)).ToList();
    }

    public async Task<List<string>> GetDealHistoryAsync(string dealId) {
        var items = await _db.ListRangeAsync($"deal:{dealId}:history");
        return items.Select(x => x.ToString()).ToList();
    }

    public async Task<List<string>> GetDealDocsAsync(string dealId) {
        var items = await _db.SetMembersAsync($"deal:{dealId}:docs");
        return items.Select(x => x.ToString()).ToList();
    }

    public async Task SeedInitialDataIfEmptyAsync() {
        if (await _db.KeyExistsAsync("clients:all")) return;

        var c1 = await AddClientAsync(new ClientModel {
            Name = "ТОВ «Агро-Вектор»",
            ClientType = "Юридична особа",
            TaxId = "38492014",
            Activity = "Сільське господарство",
            Address = "м. Дніпро, просп. Яворницького, 45",
            Phone = "+380675551234"
        });
        var c2 = await AddClientAsync(new ClientModel {
            Name = "Коваленко Олена Петрівна",
            ClientType = "Фізична особа",
            TaxId = "3120509841",
            Activity = "Приватний підприємець",
            Address = "м. Нікополь, вул. Електрометалургів, 12",
            Phone = "+380509876543"
        });

        var n1 = await AddNotaryAsync(new NotaryModel {
            FullName = "Мельник Ірина Сергіївна",
            LicenseNumber = "СВ-4512",
            Specialization = "Нерухомість та корпоративне право",
            Phone = "+380671112233",
            Status = "Активний"
        });
        var n2 = await AddNotaryAsync(new NotaryModel {
            FullName = "Бондаренко Андрій Вікторович",
            LicenseNumber = "СВ-7890",
            Specialization = "Спадщина та довіреності",
            Phone = "+380934445566",
            Status = "Активний"
        });

        var s1 = await AddServiceAsync(new ServiceModel {
            Title = "Посвідчення договору купівлі-продажу нерухомості",
            Category = "Нерухомість",
            BasePrice = 4500,
            Description = "Перевірка реєстрів та нотаріальне посвідчення договору"
        });
        var s2 = await AddServiceAsync(new ServiceModel {
            Title = "Оформлення генеральної довіреності",
            Category = "Довіреності",
            BasePrice = 1200,
            Description = "Посвідчення довіреності на розпорядження майном або транспортом"
        });

        await AddDealAsync(new DealModel {
            ClientId = c1,
            ClientName = "ТОВ «Агро-Вектор»",
            ServiceId = s1,
            ServiceTitle = "Посвідчення договору купівлі-продажу нерухомості",
            NotaryId = n1,
            NotaryName = "Мельник Ірина Сергіївна",
            Amount = 850000,
            Commission = 8500,
            Status = "Завершено",
            Description = "Купівля складського приміщення"
        }, new[] { "Статут ТОВ", "Витяг з ДРРП", "Паспорт директора" });

        await AddDealAsync(new DealModel {
            ClientId = c2,
            ClientName = "Коваленко Олена Петрівна",
            ServiceId = s2,
            ServiceTitle = "Оформлення генеральної довіреності",
            NotaryId = n2,
            NotaryName = "Бондаренко Андрій Вікторович",
            Amount = 1200,
            Commission = 1200,
            Status = "Очікує підпису",
            Description = "Довіреність на автомобіль"
        }, new[] { "Паспорт громадянина", "РНОКПП", "Свідоцтво про реєстрацію ТЗ" });
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryDealsByStatusAsync(string status) {
        var deals = await GetAllDealsAsync();
        var filtered = deals
            .Where(d => d.Status.Contains(status, StringComparison.OrdinalIgnoreCase))
            .Select(d => new QueryRow {
                Col1 = d.Id,
                Col2 = d.ClientName,
                Col3 = d.ServiceTitle,
                Col4 = d.Amount.ToString("F2"),
                Col5 = d.Status,
                Col6 = d.CreatedAt
            }).ToList();

        return (new[] { "ID", "Клієнт", "Послуга", "Сума", "Статус", "Дата" }, filtered);
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryServicesByMinPriceAsync(decimal minPrice) {
        var services = await GetAllServicesAsync();
        var filtered = services
            .Where(s => s.BasePrice >= minPrice)
            .OrderByDescending(s => s.BasePrice)
            .Select(s => new QueryRow {
                Col1 = s.Id,
                Col2 = s.Title,
                Col3 = s.Category,
                Col4 = s.BasePrice.ToString("F2"),
                Col5 = s.Description
            }).ToList();

        return (new[] { "ID", "Назва послуги", "Категорія", "Базова ціна", "Опис" }, filtered);
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryDealsByNotaryAsync(string notaryQuery) {
        var deals = await GetAllDealsAsync();
        var filtered = deals
            .Where(d => d.NotaryId == notaryQuery || d.NotaryName.Contains(notaryQuery, StringComparison.OrdinalIgnoreCase))
            .Select(d => new QueryRow {
                Col1 = d.Id,
                Col2 = d.NotaryName,
                Col3 = d.ClientName,
                Col4 = d.ServiceTitle,
                Col5 = d.Commission.ToString("F2"),
                Col6 = d.Status
            }).ToList();

        return (new[] { "ID угоди", "Нотаріус", "Клієнт", "Послуга", "Комісійні", "Статус" }, filtered);
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryActiveHighValueDealsAsync(decimal minAmount) {
        var deals = await GetAllDealsAsync();
        var filtered = deals
            .Where(d => d.Status != "Завершено" && d.Status != "Скасовано" && d.Amount >= minAmount)
            .OrderByDescending(d => d.Amount)
            .Select(d => new QueryRow {
                Col1 = d.Id,
                Col2 = d.ClientName,
                Col3 = d.NotaryName,
                Col4 = d.Amount.ToString("F2"),
                Col5 = d.Status,
                Col6 = d.Description
            }).ToList();

        return (new[] { "ID", "Клієнт", "Нотаріус", "Сума угоди", "Поточний статус", "Опис" }, filtered);
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryDealsWithMinDocsAsync(int minDocsCount) {
        var deals = await GetAllDealsAsync();
        var rows = new List<QueryRow>();

        foreach (var d in deals) {
            var docsCount = await _db.SetLengthAsync($"deal:{d.Id}:docs");
            if (docsCount >= minDocsCount) {
                var docs = await GetDealDocsAsync(d.Id);
                rows.Add(new QueryRow {
                    Col1 = d.Id,
                    Col2 = d.ClientName,
                    Col3 = d.ServiceTitle,
                    Col4 = docsCount.ToString(),
                    Col5 = string.Join(", ", docs)
                });
            }
        }

        return (new[] { "ID угоди", "Клієнт", "Послуга", "К-сть док.", "Перелік документів (Redis Set)" }, rows);
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryNotariesPerformanceAsync() {
        var notaries = await GetAllNotariesAsync();
        var deals = await GetAllDealsAsync();

        var rows = notaries.Select(n => {
            var notaryDeals = deals.Where(d => d.NotaryId == n.Id).ToList();
            var totalAmount = notaryDeals.Sum(d => d.Amount);
            var totalIncome = notaryDeals.Sum(d => d.Commission);
            var completedCount = notaryDeals.Count(d => d.Status == "Завершено");

            return new QueryRow {
                Col1 = n.FullName,
                Col2 = n.LicenseNumber,
                Col3 = notaryDeals.Count.ToString(),
                Col4 = completedCount.ToString(),
                Col5 = totalAmount.ToString("F2"),
                Col6 = totalIncome.ToString("F2")
            };
        }).OrderByDescending(r => decimal.Parse(r.Col6)).ToList();

        return (new[] { "Нотаріус", "Свідоцтво", "Усього угод", "Завершено", "Оборот угод", "Дохід контори" }, rows);
    }

    public async Task<(string[] Headers, List<QueryRow> Rows)> QueryClientsFinancialReportAsync() {
        var clients = await GetAllClientsAsync();
        var deals = await GetAllDealsAsync();

        var rows = clients.Select(c => {
            var clientDeals = deals.Where(d => d.ClientId == c.Id).ToList();
            var totalCommission = clientDeals.Sum(d => d.Commission);
            var lastService = clientDeals.FirstOrDefault()?.ServiceTitle ?? "—";

            return new QueryRow {
                Col1 = c.Name,
                Col2 = c.ClientType,
                Col3 = c.TaxId,
                Col4 = clientDeals.Count.ToString(),
                Col5 = totalCommission.ToString("F2"),
                Col6 = lastService
            };
        }).OrderByDescending(r => decimal.Parse(r.Col5)).ToList();

        return (new[] { "Клієнт", "Тип", "РНОКПП/ЄДРПОУ", "К-сть угод", "Принесений дохід", "Остання послуга" }, rows);
    }
}
