export function connectCloud(project: string, key: string): {
  login(email: string, password: string): Promise<string>;
  read(): Promise<{ revision:number; payload:{version:number; classes:unknown[]; students:unknown[]; slots:unknown[]; scores:unknown[]}; updated_at:string } | null>;
  write(revision: number, payload: object): Promise<number>;
};
