/* For nt-ot-control.pl. Reads "Q form" and "V lemma form" lines (one byte per
 * letter) and prints, for each Q form, every lemma with a form whose edit
 * distance is within the given share of the longer length: form lemma distance
 * form. The nearest form of each lemma is given.
 *   cc -O2 -o nt-lookalikes nt-lookalikes.c; nt-lookalikes 0.34 < in > out */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define L 64
typedef struct { char l[L], f[L]; int n; } V;
static int lev(const char *a, int n, const char *b, int m, int cap) {
  int p[L], c[L];
  for (int j = 0; j <= m; j++) p[j] = j;
  for (int i = 1; i <= n; i++) {
    int lo = c[0] = i;
    for (int j = 1; j <= m; j++) {
      int v = p[j-1] + (a[i-1] != b[j-1]);
      if (p[j] + 1 < v) v = p[j] + 1;
      if (c[j-1] + 1 < v) v = c[j-1] + 1;
      c[j] = v; if (v < lo) lo = v;
    }
    if (lo > cap) return 99;
    memcpy(p, c, sizeof(int) * (m + 1));
  }
  return p[m];
}
static int cmp(const void *x, const void *y) { return strcmp(((V *)x)->l, ((V *)y)->l); }
int main(int argc, char **argv) {
  double T = atof(argv[1]); int nv = 0, nq = 0; char k[4], x[L], y[L];
  V *v = malloc(sizeof(V) * 400000); char (*q)[L] = malloc(400000L * L);
  while (scanf("%3s", k) == 1) {
    if (nv >= 400000 || nq >= 400000) return 2;
    if (*k == 'Q') { if (scanf("%63s", x) != 1) return 1; strcpy(q[nq++], x); }
    else { if (scanf("%63s %63s", x, y) != 2) return 1; strcpy(v[nv].l, x); strcpy(v[nv].f, y); v[nv++].n = strlen(y); }
  }
  qsort(v, nv, sizeof(V), cmp);
  for (int i = 0; i < nq; i++) {
    int n = strlen(q[i]); double b = 9; int bi = -1;
    for (int j = 0; j <= nv; j++) {
      if (j == nv || (j && strcmp(v[j].l, v[j-1].l))) {
        if (bi >= 0) printf("%s %s %.4f %s\n", q[i], v[bi].l, b, v[bi].f);
        b = 9; bi = -1; if (j == nv) break;
      }
      int m = v[j].n, big = n > m ? n : m, cap = (int)(T * big + 1e-9);
      if (abs(n - m) > cap) continue;
      int d = lev(q[i], n, v[j].f, m, cap);
      if (d <= cap && (double)d / big < b) { b = (double)d / big; bi = j; }
    }
  }
}
