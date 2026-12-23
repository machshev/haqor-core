# Control for "the Syriac misread the Greek": looks for the same look-alike
# misreadings in the Peshitta Torah, which was made from Hebrew, and in Syriac
# books made from Greek. See doc/nt-original-language/evidence/ot-control.md.
# Run from the repository root:
#   perl scripts/nt-ot-control.pl PESHITTA LXX WORKDIR
# PESHITTA is a checkout of github.com/ETCBC/peshitta; LXX holds word.tf,
# lex_utf8.tf, book.tf, chapter.tf and verse.tf from github.com/CenterBLC/LXX
# (tf/1935). WORKDIR receives hits.tsv, and the blind packet: packet.tsv for the
# readers and key.tsv, which says where each item came from.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8));
use Unicode::Normalize; use List::Util qw(min max shuffle sum0); srand(7);
my ($P, $L, $W) = @ARGV; die "usage\n" unless $W;
my $DB = 'data/haqor.db';
sub q_ { open my $f, '-|:encoding(UTF-8)', 'sqlite3', '-readonly', '-separator', "\t", $DB, $_[0] or die; map { chomp; [split /\t/, $_, -1] } <$f> }

# --- Greek forms ---
sub nf { my $s = lc NFD($_[0]); $s =~ s/\p{M}//g; $s =~ s/ς/σ/g; $s =~ s/[^α-ω]//g; $s }
# spelled as it sounded, so that itacisms cost nothing
sub ita { my $s = $_[0]; $s =~ s/ει/ι/g; $s =~ s/αι/ε/g; $s =~ s/οι/ι/g; $s =~ s/ου/U/g; $s =~ s/[ηυ]/ι/g; $s =~ s/ω/ο/g; $s =~ s/(.)\1/$1/g; $s }

# --- Syriac forms: the same surface lookup for every text ---
my %syr; @syr{split //, 'ܐܒܓܕܗܘܙܚܛܝܟܠܡܢܣܥܦܨܩܪܫܬ'} = split //, 'אבגדהוזחטיכלמנסעפצקרשת';
sub heb { my $s = join '', map { $syr{$_} // $_ } split //, NFD($_[0]); $s =~ tr/ךםןףץ/כמנפצ/; $s =~ s/[^א-ת]//g; $s }
my (%sl, %lex);
for (q_("select w.word,w.lexeme_id,l.lexeme,count(*) from nt_word n join syriac_word w using(word_id) join syriac_lexeme l using(lexeme_id) group by 1,2")) { $sl{heb($_->[0])}{$_->[1]} += $_->[3]; $lex{$_->[1]} = $_->[2] }
for (q_("select w.word,w.lexeme_id,l.lexeme from syriac_word w join syriac_lexeme l using(lexeme_id)")) { $sl{heb($_->[0])}{$_->[1]} += .1; $lex{$_->[1]} //= $_->[2] }
my %best = map { my $h = $sl{$_}; $_ => (sort { $h->{$b} <=> $h->{$a} || $a <=> $b } keys %$h)[0] } keys %sl;
my (%known, %tok);
sub syl { my ($w, $set) = @_; $tok{$set}++; my $s = $w;
  for (0..3) { if (defined $best{$s} && length $s > 1) { $known{$set}++; return $best{$s} } last unless $s =~ s/^[ודבל]// && length $s > 2 }
  $w =~ s/^ו//; $w =~ s/^ד// if length $w > 3; $lex{"?$w"} = "$w?"; "?$w" }

# --- verses: key => [set, [[form, lemma]...], [[surface, lexeme]...]] ---
my (%v, @order);
my %nb = (40=>'Matt',41=>'Mark',42=>'Luke',43=>'John',44=>'Acts',45=>'Rom',46=>'1Cor',47=>'2Cor',48=>'Gal',49=>'Eph',50=>'Phil',51=>'Col',52=>'1Thess',53=>'2Thess',54=>'1Tim',55=>'2Tim',56=>'Titus',57=>'Phlm',58=>'Heb',59=>'Jas',60=>'1Pet',61=>'2Pet',62=>'1John',63=>'2John',64=>'3John',65=>'Jude',66=>'Rev');
sub ntset { my $b = shift; $b == 46 ? 'NT 1 Corinthians' : ($b == 61 || $b >= 63) ? 'NT later Syriac (2Pet 2-3Jn Jude Rev)' : $b <= 43 ? 'NT gospels' : $b == 44 ? 'NT Acts' : 'NT letters' }
my %seenl;
for (q_("select ref,word,lemma from greek_word join greek_lemma using(lemma_id) order by ref,position")) { my ($r, $w, $l) = @$_; my $b = $r >> 16; next unless $nb{$b}; my $k = "$nb{$b} " . (($r>>8)&255) . ':' . ($r&255); $v{$k} //= [ntset($b), [], []]; push @{$v{$k}[1]}, [$w, $l] }
for (q_("select ref,word from nt_word join syriac_word using(word_id) order by ref,ord")) { my ($r, $w) = @$_; my $b = $r >> 16; next unless $nb{$b}; my $k = "$nb{$b} " . (($r>>8)&255) . ':' . ($r&255); next unless $v{$k}; my $h = heb($w); push @{$v{$k}[2]}, [$h, syl($h, $v{$k}[0])] if $h ne '' }
my %ot = (Gen=>['Genesis','T'],Exod=>['Exodus','T'],Lev=>['Leviticus','T'],Num=>['Numbers','T'],Deut=>['Deuteronomy','T'],
  Josh=>['Joshua','H'],Judg=>['Judges','H'],Ruth=>['Ruth','H'],'1Sam'=>['Samuel_1','H'],'2Sam'=>['Samuel_2','H'],'1Kgs'=>['Kings_1','H'],'2Kgs'=>['Kings_2','H'],
  Isa=>['Isaiah','P'],Ezek=>['Ezekiel','P'],Hos=>['Hosea','P'],Amos=>['Amos','P'],Jonah=>['Jonah','P'],Mic=>['Micah','P'],Zech=>['Zechariah','P'],
  Wis=>['Wisdom_of_Solomon','G'],'2Mac'=>['Maccabees_2','G'],'3Mac'=>['Maccabees_3','G'],'4Mac'=>['Maccabees_4','G'],EpJer=>['Letter_of_Jeremiah','G'],Bar=>['Baruch','G']);
my %sn = (T=>'OT Torah (from Hebrew)', H=>'OT Joshua-Kings (from Hebrew)', P=>'OT prophets (from Hebrew)', G=>'Wisdom, 2-4 Macc etc (from Greek)');
{ my %h; my @c; for my $f (qw(word lex_utf8 book chapter verse)) { open $h{$f}, '<', "$L/$f.tf" or die; while (defined(my $x = readline $h{$f})) { last if $x =~ /^\r?$/ } }
  while (1) { my %r; for my $f (keys %h) { $r{$f} = readline $h{$f}; last unless defined $r{$f}; $r{$f} =~ s/\r?\n// } last unless defined $r{word}; for (values %r) { die "node gap: $_" if defined && /^\d+\t/ } my $o = $ot{$r{book}} or next; next unless $r{verse} =~ /^\d+$/; my $k = "$r{book} $r{chapter}:$r{verse}"; $v{$k} //= [$sn{$o->[1]}, [], []]; push @{$v{$k}[1]}, [$r{word}, $r{lex_utf8}] } }
for my $b (keys %ot) { open my $h, '<', "$P/plain/0.2/$ot{$b}[0].txt" or die $b; my ($c, $vv) = (0, 0); while (<$h>) { chomp; if (/^Chapter (\d+)/) { $c = $1; $vv = 0; next } $vv = $1 if s/^(\d+)\s//; next unless $vv; my $k = "$b $c:$vv"; next unless $v{$k}; for my $w (split) { my $x = heb($w); push @{$v{$k}[2]}, [$x, syl($x, $v{$k}[0])] if $x ne '' } } }
# drop verses with one side missing or lengths far apart (numbering differs)
for my $k (keys %v) { my ($g, $s) = (scalar @{$v{$k}[1]}, scalar @{$v{$k}[2]}); delete $v{$k} if !$g || !$s || $s/$g > 1.6 || $s/$g < .35 }
@order = sort keys %v;

# --- function words are left out on both sides ---
my %fg = map { nf($_) => 1 } qw(ὁ καί δέ αὐτός οὗτος ἐκεῖνος ἐγώ σύ ἡμεῖς ὑμεῖς ὅς ὅστις τις τίς εἰς ἐν ἐκ ἐξ ἀπό ἐπί πρός διά κατά μετά παρά περί ὑπό ὑπέρ ἵνα ὅτι γάρ οὖν ἀλλά τε ἐάν εἰ ἄν μή οὐ οὐκ οὐδέ μηδέ οὔτε ὡς ὥστε καθώς ὅταν ὅτε ἤ εἰμί ἑαυτοῦ ἐμός σός ναί μέν τότε λέγω εἶπον φημί γίνομαι ἔχω πᾶς εἷς δύο τρεῖς);
my (%gf, %forms, %prop);
for my $k (@order) { for my $g (@{$v{$k}[1]}) { my $l = $g->[1]; $prop{nf $l}++ if $l =~ /^\p{Lu}/; $g->[2] = $g->[0]; $g->[0] = ita(nf $g->[0]); $g->[1] = nf $l; $gf{$g->[1]}++; $forms{$g->[1]}{$g->[0]}++ } $_ = undef for () }

# --- which Greek word each Syriac word renders: IBM model 1 over all sets ---
my (%t, @pair);
for my $k (@order) { my %g = map { $_->[1] => 1 } @{$v{$k}[1]}; my %s = map { $_->[1] => 1 } @{$v{$k}[2]}; push @pair, [[sort keys %g], [sort keys %s], $k] }
for my $it (1..6) { my (%c, %n); for my $p (@pair) { my ($g, $s) = @$p; for my $y (@$s) { my $z = 0; $z += ($t{$_}{$y} // ($it == 1 ? 1 : 0)) for @$g; $z += .02 if $it > 1; next unless $z; for my $x (@$g) { my $q = ($t{$x}{$y} // ($it == 1 ? 1 : 0)) / $z; next if $q < 1e-3; $c{$x}{$y} += $q; $n{$x} += $q } } } %t = (); for my $x (keys %c) { for my $y (keys %{$c{$x}}) { my $q = $c{$x}{$y} / $n{$x}; $t{$x}{$y} = $q if $q > 1e-3 } } }
# links: best Greek word for each Syriac word in each verse
my (%lk, %sc, %lkin); for my $p (@pair) { my ($g, $s) = @$p; for my $y (@$s) { $sc{$y}++; my ($b, $q) = ('', 0.02); for (@$g) { my $z = $t{$_}{$y} // 0; ($b, $q) = ($_, $z) if $z > $q } if ($b ne '') { $lk{$b}{$y}++ } } }
# "loose" is enough to call a word explained; "firm" is needed for the word supposedly misread
sub loose { ($lk{$_[0]}{$_[1]} // 0) >= 2 } # one more verse besides this one
my %firm; for my $g (keys %lk) { next if $fg{$g} || $prop{$g}; my $n = sum0 values %{$lk{$g}}; for my $y (keys %{$lk{$g}}) { my $c = $lk{$g}{$y}; push @{$firm{$y}}, $g if $c >= 3 && ($c/$n >= .1 || $c/$sc{$y} >= .15) } }
my %fnS; for my $g (keys %fg) { my $h = $lk{$g} or next; my $n = sum0 values %$h; $fnS{$_} = 1 for grep { $h->{$_}/$n > .1 && $h->{$_} > 200 } keys %$h }
sub stem { my $s = shift; $s =~ s/^(?:αντι|απο|απ|αφ|δια|εισ|εκ|εξ|εν|εμ|επι|επ|εφ|κατα|κατ|καθ|μετα|παρα|παρ|περι|προσ|προ|συν|συμ|συγ|υπερ|υπο|ανα|αν)(?=.{4})//; $s }
sub kin { my ($a, $b) = @_; for my $p ([$a, $b], [stem($a), stem($b)], [stem($a), $b], [$a, stem($b)]) { my ($x, $y) = @$p; my $n = min(5, length $x, length $y); return 1 if $n >= 3 && substr($x, 0, $n) eq substr($y, 0, $n) } 0 }

# --- words left unexplained in each verse ---
my (%set, %ung, %uns);
for my $k (@order) { my ($set, $G, $Y) = @{$v{$k}}; push @{$set{$set}}, $k; my %g = map { $_->[1] => $_->[0] } @$G; my %s = map { $_->[1] => $_->[0] } @$Y;
  $ung{$k} = [grep { my $g = $_; !$fg{$g} && !$prop{$g} && length($g{$g}) >= 4 && !grep { loose($g, $_) } keys %s } sort keys %g]; $_ = [$_, $g{$_}] for @{$ung{$k}};
  $uns{$k} = [grep { my $y = $_; !$fnS{$y} && $firm{$y} && !grep { loose($_, $y) } keys %g } sort keys %s] }
my @T = (.15, .2, .26, .34);
# look-alikes are worked out once for each Greek form left over, by nt-lookalikes.c
my %cand; { my (%q, %h, %need); $h{$_} = 1 for map { @$_ } values %firm; for my $k (@order) { $need{"$_->[1] $_->[0]"} = 1, $q{$_->[1]} = 1 for @{$ung{$k}} }
  my $b = sub { (my $x = $_[0]) =~ tr{α-ωU}{a-yz}; $x }; my (%un); my $u = sub { my $x = $b->($_[0]); $un{$x} = $_[0]; $x };
  system('cc', '-O2', '-o', "$W/nt-lookalikes", 'scripts/nt-lookalikes.c') == 0 or die;
  open my $o, '>', "$W/look.in" or die; print $o 'Q ', $u->($_), "\n" for sort keys %q; for my $l (sort keys %h) { print $o join(' ', 'V', $u->($l), $u->($_)), "\n" for grep { length >= 4 } sort keys %{$forms{$l}} } close $o;
  my $np = $ENV{JOBS} || 7; my @p; for my $w (0..$np-1) { my $p = fork // die; if ($p) { push @p, $p; next } exec 'sh', '-c', "awk '\$1==\"V\" || NR % $np == $w' '$W/look.in' | '$W/nt-lookalikes' $T[-1] > '$W/look.$w'" } for (@p) { waitpid $_, 0; die "look-alikes failed\n" if $? }
  my %by; for my $w (0..$np-1) { open my $i, '<', "$W/look.$w" or die; while (<$i>) { my ($q, $l, $d, $f) = split; push @{$by{$un{$q}}}, [$un{$l}, $d, $un{$f}] } }
  my %ren; for my $l (keys %lk) { $ren{$l} = { map { $_ => 1 } grep { $lk{$l}{$_} >= 3 } keys %{$lk{$l}} } }
  for my $n (keys %need) { my ($form, $lem) = split / /, $n; my $r = $ren{$lem} || {}; for my $c (@{$by{$form} || []}) { my ($h, $d, $f) = @$c; next if $h eq $lem || kin($h, $lem); my $x = $ren{$h} || {}; next if grep { $x->{$_} } keys %$r; $cand{$n}{$h} = [$d, $h, $f] } } }
sub near { my ($form, $lem, $y, $in) = @_; my $c = $cand{"$form $lem"} or return [9, '', '']; my $b = [9, '', '']; for (@{$firm{$y}}) { my $x = $c->{$_} or next; $b = $x if !$in->{$_} && $x->[0] < $b->[0] } $b }

sub scan { my ($k, $ys) = @_; my %g = map { $_->[1] => 1 } @{$v{$k}[1]}; my @r; for my $y (@$ys) { next if grep { loose($_, $y) } keys %g; my @b = (9); for my $g (@{$ung{$k}}) { my $n = near($g->[1], $g->[0], $y, \%g); next if $n->[1] eq ''; @b = ($n->[0], $g->[0], $g->[1], $n->[1], $n->[2], $y) if $n->[0] < $b[0] } push @r, [@b] if $b[0] < 9 } @r }

my $R = 40;
printf "%-40s %6s %6s %6s | %s\n", 'set', 'verses', 'words', 'left', join ' | ', map { sprintf 'within %.2f: found chance', $_ } @T;
# one job per set and block of chance rounds, run side by side; each round has
# its own seed, so the result does not depend on how the jobs are divided
my $J = $ENV{JOBS} || 7; my $B = 5; my @jobs;
for my $s (sort { @{$set{$b}} <=> @{$set{$a}} } keys %set) { push @jobs, [$s, 0, 0]; push @jobs, map { [$s, $_*$B + 1, min($R, ($_+1)*$B)] } 0..int(($R-1)/$B) }
my $dir = "$W/jobs"; mkdir $dir; my @pid;
for my $w (0..$J-1) { my $p = fork // die; if ($p) { push @pid, $p; next }
  open my $o, '>', "$dir/$w.tmp" or die;
  for my $n (grep { $_ % $J == $w } 0..$#jobs) { my ($s, $a, $b) = @{$jobs[$n]}; my @k = @{$set{$s}};
    for my $i ($a..$b) { my @pool;
      # chance: each verse is given the leftover Syriac words of other verses in its own set
      if ($i) { srand(1000 + $i); @pool = shuffle map { @{$uns{$_}} } @k }
      my @n = (0) x @T;
      for my $k (@k) { my @y = $i ? splice(@pool, 0, scalar @{$uns{$k}}) : @{$uns{$k}};
        for my $h (scan($k, \@y)) { $h->[0] <= $T[$_] + 1e-9 and $n[$_]++ for 0..$#T;
          print $o join("\t", 'H', $s, $k, $i ? 'chance' : 'real', sprintf('%.2f', $h->[0]), @$h[1..4], $lex{$h->[5]}), "\n" if $i < 2 && $h->[0] <= $T[-1] + 1e-9 } }
      print $o join("\t", 'N', $s, $i, @n), "\n" } }
  print $o "done\n"; close $o or die; rename "$dir/$w.tmp", "$dir/$w.tsv" or die; exit 0 }
for (@pid) { waitpid $_, 0; die "a job failed\n" if $? }
my (%n, @hits, $done); for my $f (glob "'$dir'/*.tsv") { open my $h, '<', $f; while (<$h>) { chomp; my ($t, @c) = split /\t/; $t eq 'N' ? ($n{$c[0]}{$c[1]} = [@c[2..$#c]]) : $t eq 'H' ? push(@hits, join "\t", @c) : $done++ } }
die "jobs missing\n" unless $done == $J; for my $s (keys %set) { defined $n{$s}{$_} or die "round $_ of $s missing" for 0..$R }
open my $o, '>', "$W/hits.tsv"; print $o "$_\n" for join("\t", qw(set verse kind distance greek form lookalike lookalike_form syriac)), sort @hits; close $o;
for my $s (sort keys %set) { my $v = @{$set{$s}}; my $left = sum0 map { scalar @{$uns{$_}} } @{$set{$s}}; my @cell;
  for my $j (0..$#T) { my @x = map { $n{$s}{$_}[$j] } 1..$R; my $m = sum0(@x)/$R; my $sd = sqrt(sum0(map { ($_-$m)**2 } @x)/($R-1)); my $f = $n{$s}{0}[$j]; push @cell, sprintf '%4d vs %5.1f±%4.1f x%.1f (%+.1f/1000v)', $f, $m, $sd, $m ? $f/$m : 0, 1000*($f-$m)/$v }
  printf "%-40s %6d %5.0f%% %6d | %s\n", $s, $v, 100*($known{$s}//0)/$tok{$s}, $left, join ' | ', @cell }

# --- blind packet: hits within .26, no references, names masked, all sets shuffled ---
my (%lem, %pn); $lem{nf $_->[0]} //= "$_->[0] '$_->[1]'" for q_("select lemma,gloss from greek_lemma");
my %gl; for (q_("select lexeme_id,meaning from syriac_gloss")) { push @{$gl{$_->[0]}}, $_->[1] }
for my $g (keys %prop) { my $h = $lk{$g} or next; $pn{$_} = 1 for grep { $h->{$_} >= .5 * $sc{$_} } keys %$h }
my %grp; for (sort @hits) { my @c = split /\t/; next if $c[2] ne 'real' || $c[3] > .26; push @{$grp{$c[0]}}, [@c] }
srand(26); my @pk; for my $s (sort keys %grp) { next if $s =~ /Joshua|prophets/; my @h = shuffle @{$grp{$s}}; push @pk, @h[0..min(149, $#h)] }
@pk = shuffle @pk; open my $pf, '>', "$W/packet.tsv"; open my $kf, '>', "$W/key.tsv"; my $n = 0;
print $pf join("\t", qw(item greek_context greek_word lookalike lookalike_form syriac_context syriac_word syriac_meaning)), "\n"; print $kf join("\t", qw(item set verse distance)), "\n";
for my $c (@pk) { my ($set, $k, undef, $d, $l, $form, $h, $hf, $y) = @$c; $n++; my ($G, $Y) = @{$v{$k}}[1, 2];
  my ($i) = grep { $G->[$_][1] eq $l && $G->[$_][0] eq $form } 0..$#$G; my ($j) = grep { $lex{$Y->[$_][1]} eq $y } 0..$#$Y; die "$k" unless defined $i && defined $j;
  my $gc = join ' ', map { $prop{$G->[$_][1]} ? '[name]' : $_ == $i ? "*$G->[$_][2]*" : $G->[$_][2] } max(0, $i-4)..min($#$G, $i+4);
  my $sc = join ' ', map { $pn{$Y->[$_][1]} ? '[name]' : $_ == $j ? "*$Y->[$_][0]*" : $Y->[$_][0] } max(0, $j-4)..min($#$Y, $j+4);
  my $id = $Y->[$j][1]; print $pf join("\t", $n, $gc, $lem{$l} // $l, $lem{$h} // $h, $hf, $sc, $y, join('; ', @{$gl{$id} || ['(not in the NT word list)']})), "\n"; print $kf join("\t", $n, $set, $k, $d), "\n" }
printf "packet: %d items\n", $n;
