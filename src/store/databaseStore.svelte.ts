import type { Account } from "../types/accounts";
import type { Database } from "../types/database";
import type { Table, TableGroup } from "../types/tables";

export class DatabaseStore {
    accounts = $state<Account[]>([
        {
            name: "Tom",
            logs: [{ command:"ping;", time:"23:00" }, { command:"create table restuarant ( id INT PRIMARY KEY, cust_name VARCHAR );", time:"23:00" }]
        },
        {
            name: "Tim",
            logs: [{ command:"ping;", time:"23:00" }, { command:"create table restuarant ( id INT PRIMARY KEY, cust_name VARCHAR );", time:"23:00" }]
        },
        {
            name: "Toe",
            logs: [{ command:"ping;", time:"23:00" }, { command:"create table restuarant ( id INT PRIMARY KEY, cust_name VARCHAR );", time:"23:00" }]
        },
        {
            name: "Tam",
            logs: [{ command:"ping;", time:"23:00" }, { command:"create table restuarant ( id INT PRIMARY KEY, cust_name VARCHAR );", time:"23:00" }]
        },
        {
            name: "Tomb",
            logs: [{ command:"ping;", time:"23:00" }, { command:"create table restuarant ( id INT PRIMARY KEY, cust_name VARCHAR );", time:"23:00" }]
        }
    ]);
    databases = $state<Database[]>([
        {
            name: "Users",
            url: ""
        },
        {
            name: "Customers",
            url: ""
        },
        {
            name: "Shows",
            url: ""
        }
    ]);
    tableGroups = $state<TableGroup[]>([
        {
            name: "Customer Information",
            tables: [
                {
                    name: "Customers",
                    x: -50,
                    y: -20
                },
                {
                    name: "Addresses",
                    x: 250,
                    y: 70
                },
                {
                    name: "Preferences",
                    x: 10,
                    y: 140
                }
            ],
            colour: "#BA8D68",
            x: 50,
            y: 50,
            w: 600,
            h: 380
        },
        {
            "name": "Products",
            tables: [
                {
                    name: "Orders",
                    x: -20,
                    y: 100,
                },
                {
                    name: "Products",
                    x: 250,
                    y: 0,
                }
            ],
            colour: "#68BA79",
            x: 250,
            y: 450,
            w: 600,
            h: 360
        }
    ]);
    selected_table_group = $state<TableGroup | null>(null);
    selected_table = $state<Table | null>(null);
    current_account = $state<Account | null>(null);
    looking_at_account = $state<Account | null>(null);
}

export const databaseStore = new DatabaseStore();

