
export interface Table {
    name: string,
    x: number,
    y: number,
}

export interface TableGroup {
    name: string,
    tables: Table[],
    colour: string,
    x: number,
    y: number,
    w: number,
    h: number,
}
