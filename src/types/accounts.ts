
export interface Account {
    name: string
    logs?: AccountLogs[] 
}

export interface AccountLogs {
    command: string,
    time: string
}

