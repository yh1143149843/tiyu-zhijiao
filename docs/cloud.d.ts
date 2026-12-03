export function connectCloud(project: string, key: string): {
  login(email: string, password: string): Promise<string>;
  sendPhoneCode(phone: string): Promise<void>;
  verifyPhone(phone: string, token: string): Promise<string>;
  read(): Promise<{ revision:number; payload:{version:number; classes:unknown[]; students:unknown[]; slots:unknown[]; scores:unknown[]}; updated_at:string } | null>;
  readTeaching(): Promise<{ revision:number; payload:{version:number; documents:TeachingRecord[]} } | null>;
  writeTeaching(revision: number, documents: TeachingRecord[]): Promise<number>;
  write(revision: number, payload: object): Promise<number>;
};
export interface TeachingRecord {
  id: string;
  kind: string;
  year: number;
  month: number;
  title: string;
  content: string;
  updatedAt: number;
  deleted: boolean;
}
export function mergeTeaching(local: TeachingRecord[], remote: TeachingRecord[]): TeachingRecord[];
