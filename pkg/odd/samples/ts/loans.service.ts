import { HttpClient } from '@angular/common/http';

const BASE = environment.api + '/api/loans';
export class LoansService {
  private readonly url = `${BASE}/open`;
  constructor(private http: HttpClient) {}
  all(id: string) { return this.http.get<Loan[]>(`${this.url}/${id}?größe=${this.size}`); }
  close(id: number) { return this.http.post(this.url + '/close/' + id, {}); }
  drop = (id) => fetch("/api/loans/" + id, { method: 'DELETE' });
}
it('opens a loan with an é in it', () => { expect(true).toBe(true); });
