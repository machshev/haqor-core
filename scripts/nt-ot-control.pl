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
# daniel mode: both Greek Daniels, keyed by the Peshitta (and Aramaic) numbering
my $DAN = ($ARGV[3] // '') =~ /^(?:daniel|nt|less)$/; my %dan;
sub danmt { my ($c, $n) = @_; $c == 3 && $n > 23 ? ($n > 90 ? (3, $n - 67) : ()) : $c == 4 ? ($n < 4 ? (3, $n + 30) : (4, $n - 3)) : ($c, $n) }
if ($DAN) { my %h; for my $f (qw(word lex_utf8 book chapter verse)) { open $h{$f}, '<', "$L/$f.tf" or die; while (defined(my $x = readline $h{$f})) { last if $x =~ /^\r?$/ } }
  while (1) { my %r; for my $f (keys %h) { $r{$f} = readline $h{$f}; last unless defined $r{$f}; $r{$f} =~ s/\r?\n// } last unless defined $r{word}; next unless $r{verse} =~ /^\d+$/ && $r{book} =~ /^Dan(Th)?$/; my $th = $1; next if !$th && $r{chapter} !~ /^[237]$/; my ($c, $n) = danmt($r{chapter}, $r{verse}) or next;
    my $aram = $c == 2 ? $n >= 4 : $c > 2 && $c < 8; next if !$th && !$aram; my $k = ($th ? 'DanTh' : 'DanOG') . " $c:$n"; $v{$k} //= [$th ? $aram ? 'Daniel Theodotion (from Aramaic)' : 'Daniel Theodotion (from Hebrew)' : 'Daniel Old Greek (from Aramaic)', [], []]; push @{$v{$k}[1]}, [$r{word}, $r{lex_utf8}] }
  open my $h, '<', "$P/plain/0.2/Daniel.txt" or die; my ($c, $vv) = (0, 0); while (<$h>) { chomp; if (/^Chapter (\d+)/) { $c = $1; $vv = 0; next } $vv = $1 if s/^(\d+)\s//; next unless $vv; next if $c == 3 && $vv > 33; for my $w (split) { my $x = heb($w); next if $x eq ''; for my $b (qw(DanTh DanOG)) { my $k = "$b $c:$vv"; push @{$v{$k}[2]}, [$x, syl($x, $v{$k}[0])] if $v{$k} } } } }
# less mode: less familiar books whose route is known, see evidence/less-familiar.md
my $LESS = ($ARGV[3] // q()) eq "less"; my (%aram1, %grp1);
if ($LESS) {
  # units of 1 Esdras (right) that answer to Aramaic Ezra (left)
  my @u = map { [split /=/] } qw(4:12=2:14 4:13=2:15 4:14=2:16 4:15=2:17 4:16=2:18 4:17=2:19 4:18-19=2:20-21 4:20=2:22 4:21=2:23 4:22=2:24 4:23=2:25 4:24=2:26
    5:1=6:1 5:2=6:2 5:3-4=6:3-4 5:5=6:5-6 5:7-8=6:8-9 5:9=6:10 5:10=6:11 5:11=6:12-13 5:12=6:14-15 5:13=6:16 5:14=6:17 5:15=6:18 5:16=6:19 5:17=6:20-21
    6:1-4=6:22-24 6:5=6:25 6:6-7=6:26 6:8=6:27-28 6:9=6:29 6:10=6:30 6:11=6:31 6:12=6:32-33 6:13=7:1 6:14=7:2-4 6:15=7:5 6:16=7:6 6:17=7:7-8 6:18=7:9
    7:12=8:9 7:13=8:10 7:14=8:11-12 7:15-17=8:13-15 7:18=8:16 7:19=8:17 7:20=8:18 7:21=8:19 7:22=8:20 7:23=8:21 7:24=8:22 7:25=8:23 7:26=8:24);
  my (%g1, %s1); for (@u) { my ($e, $g) = @$_; for ([$e, \%s1], [$g, \%g1]) { my ($c, $a, $b) = $_->[0] =~ /^(\d+):(\d+)(?:-(\d+))?$/ or die; my $t = $_->[1]; $t->{"$c:$_"} = "1Esdr/Ezra $e" for $a..($b // $a) } }
  my $isar = sub { my ($c, $n) = @_; $c == 4 && $n >= 8 || $c == 5 || $c == 6 && $n <= 18 || $c == 7 && $n >= 12 && $n <= 26 };
  my $heb = sub { my ($c, $n) = @_; $c <= 10 ? $c == 1 || $c == 3 || $c == 4 && $n < 8 || $c == 6 && $n > 18 || $c == 7 && ($n >= 6 && $n < 12 || $n > 26) || $c == 8 && $n > 14 || $c == 9 || $c == 10 && $n < 18 : (grep { $c - 10 == $_ } 1, 2, 4, 5, 6, 8, 9, 13) };
  my %h; for my $f (qw(word lex_utf8 book chapter verse)) { open $h{$f}, "<", "$L/$f.tf" or die; while (defined(my $x = readline $h{$f})) { last if $x =~ /^\r?$/ } }
  while (1) { my %r; for my $f (keys %h) { $r{$f} = readline $h{$f}; last unless defined $r{$f}; $r{$f} =~ s/\r?\n// } last unless defined $r{word}; next unless $r{verse} =~ /^\d+$/ && $r{book} =~ /^(?:[12]Esdr|1Mac)$/; my ($c, $n) = @r{qw(chapter verse)}; my ($k, $s);
    if ($r{book} eq "1Mac") { next if $c > 12; ($k, $s) = ("1Mac $c:$n", "M1 1 Maccabees") }
    elsif ($r{book} eq "1Esdr") { $k = $g1{"$c:$n"} or next; $s = "E3 1 Esdras (from Aramaic)" }
    else { if ($c <= 10 && $isar->($c, $n)) { $s = "E1 Ezra (from Aramaic)" } elsif ($heb->($c, $n)) { $s = "H1 Ezra-Nehemiah (from Hebrew)" } else { next } $k = $c <= 10 ? "Ezra $c:$n" : "Neh " . ($c - 10) . ":$n" }
    $v{$k} //= [$s, [], []]; push @{$v{$k}[1]}, [$r{word}, $r{lex_utf8}] }
  for my $q (["Ezra", "Ezra"], ["Nehemia", "Neh"], ["Maccabees_1_A", "1Mac"]) { open my $h, "<", "$P/plain/0.2/$q->[0].txt" or die; my ($c, $vv) = (0, 0); while (<$h>) { chomp; if (/^Chapter (\d+)/) { $c = $1; $vv = 0; next } $vv = $1 if s/^(\d+)\s//; next unless $vv;
      for my $w (split) { my $x = heb($w); next if $x eq ""; for my $k ("$q->[1] $c:$vv", $q->[1] eq "Ezra" ? $s1{"$c:$vv"} // () : ()) { push @{$v{$k}[2]}, [$x, syl($x, $v{$k}[0])] if $v{$k} } } } }
}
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

# --- reverse mode: perl scripts/nt-ot-control.pl PESHITTA LXX WORKDIR reverse ---
# The mirror of the senses mode, see evidence/reverse-senses.md: places where a
# Greek word left unexplained fits another sense of a leftover Syriac word, or
# another word with the same consonants or the same root. Writes three blind
# packets: the reverse screen (C), the old senses items (A) and whole verses (B).
if (($ARGV[3] // '') =~ /^(?:reverse|daniel|nt|less)$/) {
  my %stop = map { $_ => 1 } qw(the and for with from that this into upon one not make have give take thing things person become used also any all its his her out off away aphel pael ethpaal ethpeel plural part);
  my $wd = sub { map { s/(?:ing|ed|es|s|ness|ment|ly|er)$//r } grep { length > 2 && !$stop{$_} } split /[^a-z]+/, lc($_[0] // '') };
  my (%root, %byroot); for (q_("select lexeme_id,root_id from syriac_lexeme")) { next unless $_->[1]; $root{$_->[0]} = $_->[1]; push @{$byroot{$_->[1]}}, $_->[0] }
  my (%first, %other, %sg, %gl); for my $m (q_("select lexeme_id,meaning from syriac_gloss order by gloss_id")) { my ($y, $t) = @$m; push @{$gl{$y}}, $t; for my $p (split /;/, $t) { my @w = $wd->($p); $sg{$y}{$_} = 1 for @w; if ($first{$y}) { $other{$y}{$_} = 1 for @w } else { $first{$y} = { map { $_ => 1 } @w } } } }
  my (%main, %lm); for my $m (q_("select lemma,gloss from greek_lemma")) { my $n = nf($m->[0]); $main{$n}{$_} = 1 for $wd->($m->[1]); $lm{$n} //= "$m->[0] '$m->[1]'" }
  my $fits = sub { my ($g, $y) = @_; return 1 if $firm{$y} && grep { $_ eq $g } @{$firm{$y}}; !!grep { $main{$g}{$_} } keys %{$sg{$y} || {}} };
  my $why = sub { my ($g, $y, $sf) = @_; return '' if grep { $main{$g}{$_} } keys %{$first{$y} || {}}; return '' if $firm{$y} && grep { $_ eq $g } @{$firm{$y}};
    return 'sense' if grep { $main{$g}{$_} } keys %{$other{$y} || {}};
    for my $s ($sf, map { $sf =~ s/^[ודבל]{$_}//r } 1..2) { last if length $s < 2; for my $z (sort keys %{$sl{$s} || {}}) { return "letters $lex{$z}" if $z ne $y && $fits->($g, $z) } }
    if (my $r = $root{$y}) { for my $z (@{$byroot{$r}}) { return "root $lex{$z}" if $z ne $y && $fits->($g, $z) } } '' };
  my (%un, %uy, %by, %hit, %n); push @{$by{$v{$_}[0]}}, $_ for @order;
  for my $k (@order) { my ($s, $G, $Y) = @{$v{$k}}; my %g = map { $_->[1] => 1 } @$G; my %s; $s{$_->[1]} //= $_->[0] for @$Y;
    $un{$k} = [grep { my $g = $_; $main{$g} && !$fg{$g} && !$prop{$g} && !grep { loose($g, $_) } keys %s } sort keys %g];
    $uy{$k} = [map { [$_, $s{$_}] } grep { my $y = $_; $y !~ /^\?/ && !$fnS{$y} && !grep { loose($_, $y) } keys %g } sort keys %s] }
  for my $s (sort keys %by) { for my $i (0..20) { my @pool; if ($i) { srand(700+$i); @pool = shuffle map { @{$uy{$_}} } @{$by{$s}} }
      for my $k (@{$by{$s}}) { my @y = $i ? splice(@pool, 0, scalar @{$uy{$k}}) : @{$uy{$k}}; for my $g (@{$un{$k}}) { for my $y (@y) { my $r = $why->($g, @$y) or next; $n{$s}[$i]++; push @{$hit{$s}}, [$k, $g, $y->[0], $r] unless $i } } } } }
  for my $s (sort keys %by) { my @c = map { $n{$s}[$_] // 0 } 1..20; printf "%-42s %5d verses  found %4d  chance %6.1f | %s\n", $s, scalar @{$by{$s}}, $n{$s}[0] // 0, sum0(@c)/20, join ', ', map { my $t = $_; "$t " . grep { $_->[3] =~ /^$t/ } @{$hit{$s} || []} } qw(sense letters root) }
  my %pn; for my $g (keys %prop) { my $x = $lk{$g} or next; $pn{$_} = 1 for grep { $x->{$_} >= .5 * $sc{$_} } keys %$x }
  my $line = sub { my ($X, $names, $i, $w) = @_; join ' ', map { my $t = $names->{$X->[$_][1]} ? '[name]' : $X->[$_][2] // $X->[$_][0]; defined $i && $_ == $i ? "*$t*" : $t } defined $i ? (max(0, $i-$w)..min($#$X, $i+$w)) : (0..$#$X) };
  my $emit = sub { my ($f, @r) = @_; open my $p, '>', "$W/$f.packet.tsv" or die; open my $q, '>', "$W/$f.key.tsv" or die; my $n = 0; for (shuffle @r) { $n++; print $p join("\t", "$f$n", @{$_->[1]}), "\n"; print $q join("\t", "$f$n", @{$_->[0]}), "\n" } close $p; close $q; print "packet $f: $n items\n" };
  # nt mode: every New Testament verse, with Theodotion scattered through as calibration
  if ($ARGV[3] eq 'nt') { srand(83); $emit->('N', map { my ($s, $G, $Y) = @{$v{$_}}; [[$s, $_], [$line->($G, \%prop), $line->($Y, \%pn)]] } grep { $v{$_}[0] =~ /^NT|Theodotion \(from Aramaic/ } @order); exit }
  if ($LESS) { srand(97); my (@d, %by1, %mt); my %nm = map { heb($_) => 1 } qw(רחומ שמשי ארתחששתא ארתחשסתא ארתחששסתא ירושלמ יהודיא יהודיא ישראל דריוש כורש חגי זכריה עדוא זרבבל שאלתיאל ישוע יוצדק תתני שתרבוזני נבוכדנצר בבל ששבצר עזרא פרס יהוד אחמתא מדי אסנפר שמרינ דינא ארכוי בבליא שושנכיא דהוא עלמיא מצרינ לויא כסדאה אפרסיא טרפליא אפרסתכיא אפרסכיא);
    for (q_("select ((ref>>8)&255)||q||(ref&255), cons from (select ref, position, cons, char(58) q from word join surface using(surface_id) where ref>>16=36) order by ref, position")) { my $w = heb($_->[1]); (my $b = $w) =~ s/^[ולבדמ](?=...)//; push @{$mt{$_->[0]}}, $nm{$w} || $nm{$b} ? "[name]" : $w }
    for my $k (@order) { my $s = $v{$k}[0]; my $t = $s =~ /^(?:E1|E3|H1|M1)/ ? $s : $s =~ /Theodotion \(from Aramaic/ ? "Th Theodotion" : $k =~ /^(?:Judg|Ruth|2Sam|2Kgs) / ? "H2 Judges-Kings (from Hebrew)" : $k =~ /^(?:[234]Mac|Wis) / ? "G1 2-4 Maccabees, Wisdom (Greek)" : $s =~ /^NT (?!later)/ ? "NT 22 books" : next; push @{$by1{$t}}, $k }
    for my $t (sort keys %by1) { my @k = @{$by1{$t}}; @k = (shuffle @k)[0..min(399, $#k)] if $t =~ /^(?:H2|M1|G1|NT)/; print "$t: ", scalar @k, " of ", scalar @{$by1{$t}}, "\n";
      push @d, map { [[$t, $_], [$line->($v{$_}[1], \%prop), $line->($v{$_}[2], \%pn)]] } @k;
      push @d, map { /(\d+:\d+)/; [["E2 Ezra v the Aramaic itself", $_], [$line->($v{$_}[1], \%prop), join " ", @{$mt{$1} || die $_}]] } @k if $t =~ /^E1/ }
    $emit->("L", @d); exit }
  if ($DAN) { srand(71); my @d; my %nm = map { $_ => 1 } qw(דניאל נבוכדנצר נבכדנצר שׁדרכ שדרכ מישׁכ מישכ עבד עבדנגו נגו בלטשאצר בלטשצר בלשאצר דריוש כורש חנניה מישאל עזריה בבל בבלה בבליא כשדאי כשדיא כשדיא כשׂדימ כשׂדאינ אריוכ ארמית יהוד יהודיא ירושלמ מדי ופרס מדיא); my %mt;
    for (q_("select ((ref>>8)&255)||':'||(ref&255), cons from word join surface using(surface_id) where ref>>16=35 order by ref, position")) { my $w = $_->[1]; (my $b = $w) =~ s/^[ולבדמ](?=...)//; push @{$mt{$_->[0]}}, $nm{$w} || $nm{$b} ? '[name]' : heb($w) }
    for my $k (@order) { next unless $k =~ /^Dan(Th|OG) (.*)/; my ($t, $r) = ($1, $2); my ($s, $G, $Y) = @{$v{$k}}; push @d, [[$s, $k, 'Peshitta'], [$line->($G, \%prop), $line->($Y, \%pn)]];
      push @d, [["$s v Aramaic text", $k, 'Aramaic'], [$line->($G, \%prop), join ' ', @{$mt{$r} || die $r}]] if $s =~ /Theodotion \(from Aramaic/ }
    my @nt = grep { $v{$_}[0] =~ /^NT (?!later)/ && !(/ 1:(\d+)$/ && $1 <= 10) } @order; push @d, map { [['NT, 22 books', $_, 'Peshitta'], [$line->($v{$_}[1], \%prop), $line->($v{$_}[2], \%pn)]] } (shuffle @nt)[0..399];
    $emit->('D', @d); exit }
  srand(53); my $cap = 250; my @c;
  for my $s (sort keys %hit) { my @x = shuffle @{$hit{$s}}; my $m = $s =~ /^NT/ ? @x : min($cap, scalar @x); for my $h (@x[0..$m-1]) { my ($k, $g, $y, $r) = @$h; my ($G, $Y) = @{$v{$k}}[1, 2]; my ($i) = grep { $G->[$_][1] eq $g } 0..$#$G; my ($j) = grep { $Y->[$_][1] eq $y } 0..$#$Y;
      push @c, [[$s, $k, $r], [$line->($G, \%prop, $i, 6), $lm{$g} // $g, $line->($Y, \%pn, $j, 6), "$lex{$y}: " . join('; ', @{$gl{$y} || ['?']})]] } }
  $emit->('C', @c);
  my @a; { open my $f, '<', 'doc/nt-original-language/evidence/ot-control-senses.tsv' or die; <$f>; while (<$f>) { chomp; my @x = split /\t/, $_, -1; push @a, [[@x[0..2]], [@x[3..6]]] } } $emit->('A', @a);
  my @b; for my $k (@order) { my ($s, $G, $Y) = @{$v{$k}}; next unless $s =~ /^NT|Torah/ && $k =~ / 1:(\d+)$/ && $1 <= 10; push @b, [[$s, $k, 'opening'], [$line->($G, \%prop), $line->($Y, \%pn)]] } $emit->('B', @b);
  exit }

# --- senses mode: perl scripts/nt-ot-control.pl PESHITTA LXX WORKDIR senses ---
# Two further controls, see evidence/ot-control-senses.md: how widely the Syriac
# renderings of one Greek word are spread, and places where the Syriac fits
# another sense, or a part, of a Greek word left unexplained.
if (($ARGV[3] // '') eq 'senses') { require JSON::PP;
  my %dic = map { nf($_->[0]) => 1 } q_("select lemma from greek_lemma"); my %root = map { $_->[0] => $_->[1] } @{[q_("select lexeme_id,root_id from syriac_lexeme")]}; my $rt = sub { my $y = $_[0]; $root{$y} ? "r$root{$y}" : $y };
  # spread: Greek words found in 3-8 verses of a set, and whether any two of those
  # verses share a Syriac root more than its frequency there would explain
  my %grp = ('NT Acts' => 'NT Acts and letters', 'NT letters' => 'NT Acts and letters', 'NT 1 Corinthians' => 'NT Acts and letters');
  my (%sv, %df, %at); for my $k (@order) { my $s = $grp{$v{$k}[0]} // $v{$k}[0]; my %y = map { $rt->($_->[1]) => 1 } @{$v{$k}[2]}; $sv{$s}{$k} = \%y; $df{$s}{$_}++ for keys %y; my %g = map { $_->[1] => 1 } @{$v{$k}[1]}; push @{$at{$s}{$_}}, $k for grep { !$fg{$_} && !$prop{$_} } keys %g }
  my $mine = sub { my ($k, $l) = @_; my %h; for my $y (map { $_->[1] } @{$v{$k}[2]}) { next if $fnS{$y}; my $z = $t{$l}{$y} // 0; next if grep { $_ ne $l && ($t{$_}{$y} // 0) > $z } map { $_->[1] } @{$v{$k}[1]}; $h{$rt->($y)} = 1 } \%h };
  my $best = sub { my ($s, $ks, $l) = @_; my $N = keys %{$sv{$s}}; my $n = @$ks; my %c; for my $k (@$ks) { $c{$_}++ for keys %{$l ? $mine->($k, $l) : $sv{$s}{$k}} } my ($b, $w) = (1, "");
    for my $y (keys %c) { my $c = $c{$y}; next if $c < 2; my $p = $df{$s}{$y}/$N; my ($tail, $q) = (0, (1-$p)**$n); for my $i (0..$n) { $tail += $q if $i >= $c; $q *= ($n-$i)/($i+1)*$p/(1-$p) if $p < 1 } ($b, $w) = ($c, $y) if $tail < .03 && $c > $b } wantarray ? ($b, $w) : $b };
  my $pid = fork // die; if (!$pid) { open my $o, '>', "$W/spread.tsv"; print $o join("\t", qw(set lemma verses most_alike shared refs)), "\n"; my (%d, %tot, %same, %all);
  for my $s (sort keys %at) { for my $l (sort keys %{$at{$s}}) { my $ks = $at{$s}{$l}; my $n = @$ks; next if $n < 3 || $n > 8 || !$dic{$l};
      next if grep { grep { /^\?/ } keys %{$mine->($_, $l)} } @$ks; # a word matched by its letters only
     my ($b, $sh) = $best->($s, $ks, $l); $tot{$s}{$n}++; $d{$s}{$n}++ if $b == 1; $same{$s} += $b; $all{$s} += $n; print $o join("\t", $s, $l, $n, $b, join("/", sort map { $lex{$_} } grep { $rt->($_) eq $sh } keys %lex) || "-", join ', ', @$ks), "\n" } }
  print "spread: Greek words whose Syriac differs in every verse, by number of verses\n";
  for my $s (sort keys %tot) { printf "%-42s %s\n", $s, join '  ', map { my $t = $tot{$s}{$_} // 0; $t ? sprintf('%d: %d/%d=%.0f%%', $_, $d{$s}{$_}//0, $t, 100*($d{$s}{$_}//0)/$t) : "$_: -" } 3..8; printf "%-42s most-used rendering covers %.0f%% of verses\n", '', 100*$same{$s}/$all{$s} }
    exit 0 }
  # other senses: dictionary words, words cited in the entry, and parts of the word
  my $J = JSON::PP->new->utf8; my (%bold, %cite, %part); my %stop = map { $_ => 1 } qw(the and for with from that this into upon one not make have give take thing things person become used also any all its his her out off away);
  my $wd = sub { return unless defined $_[0]; map { s/(?:ing|ed|es|s|ness|ment|ly|er)$//r } grep { length > 2 && !$stop{$_} } split /[^a-z]+/, lc $_[0] };
  my %inNT; $inNT{nf $_->[0]} = 1 for q_("select lemma from greek_lemma");
  open my $lx, '<:raw', 'src_texts/STEPBible-Data/greek_lexicon.jsonl' or die; while (<$lx>) { my $e = $J->decode($_); next if ($e->{source} // '') ne 'abbott-smith'; my $h = nf($e->{headword}); my @q = ($e->{body}{senses}); while (@q) { my $x = shift @q; if (ref $x eq 'ARRAY') { push @q, @$x } elsif (ref $x eq 'HASH') { if (defined $x->{t}) { if ($x->{b}) { $bold{$h}{$_} = 1 for $wd->($x->{t}) } elsif ($x->{g} && $x->{t} !~ /\./) { my $c = nf($x->{t}); $cite{$h}{$c} = 1 if length $c > 3 && $c ne $h } } else { push @q, grep { ref } values %$x } } } }
  open my $rf, '<', 'src_texts/STEPBible-Data/greek_roots.tsv' or die; while (<$rf>) { chomp; my ($l, $r) = split /\t/; ($l, $r) = (nf($l), nf($r)); $part{$l}{$r} = 1 if $l ne $r && !$fg{$r} }
  my %sg; for my $m (q_("select lexeme_id,meaning from syriac_gloss")) { $sg{$m->[0]}{$_} = 1 for $wd->($m->[1]) }
  my $why = sub { my ($g, $y) = @_; for my $p (sort keys %{$part{$g} || {}}) { return "part $p" if ($lk{$p}{$y} // 0) >= 3 && $firm{$y} && grep { $_ eq $p } @{$firm{$y}} } for my $c (sort keys %{$cite{$g} || {}}) { return "cited $c" if $firm{$y} && grep { $_ eq $c } @{$firm{$y}} } my @w = grep { $bold{$g}{$_} } sort keys %{$sg{$y} || {}}; @w ? "sense @w" : '' };
  my %main; for my $m (q_("select lemma,gloss from greek_lemma")) { $main{nf $m->[0]}{$_} = 1 for $wd->($m->[1]) }
  my $plain = sub { my ($g, $y, $r) = @_; my $s = $sg{$y} || {}; return 1 if grep { $main{$g}{$_} } keys %$s; $r !~ /^sense/ && grep { $bold{$g}{$_} } keys %$s };
  my (%memo, %n, %hit, %elig); my $w = sub { $memo{"$_[0] $_[1]"} //= do { my $r = $why->(@_); $r ne '' && $plain->(@_, $r) ? '' : $r } };
  my (%un, %uy); my %by; push @{$by{$v{$_}[0]}}, $_ for @order;
  for my $k (@order) { my ($s, $G, $Y) = @{$v{$k}}; my %g = map { $_->[1] => 1 } @$G; my %s = map { $_->[1] => 1 } @$Y; $un{$k} = [grep { my $g = $_; $inNT{$g} && !$fg{$g} && !$prop{$g} && !grep { loose($g, $_) } keys %s } sort keys %g]; $uy{$k} = [grep { my $y = $_; !$fnS{$y} && !grep { loose($_, $y) } keys %g } sort keys %s]; $elig{$s} += @{$un{$k}} }
  for my $s (keys %by) { for my $i (0..20) { my @pool; if ($i) { srand(500+$i); @pool = shuffle map { @{$uy{$_}} } @{$by{$s}} } for my $k (@{$by{$s}}) { my @y = $i ? splice(@pool, 0, scalar @{$uy{$k}}) : @{$uy{$k}}; for my $g (@{$un{$k}}) { for my $y (@y) { my $r = $w->($g, $y) or next; $n{$s}[$i]++; push @{$hit{$s}}, [$k, $g, $y, $r] unless $i } } } } }
  print "\nsecond senses and parts: found, chance, unexplained Greek words searched\n"; for my $s (sort keys %by) { my @c = map { $n{$s}[$_] // 0 } 1..20; printf "%-42s %5d verses  found %4d  chance %6.1f  searched %6d  | %s\n", $s, scalar @{$by{$s}}, $n{$s}[0] // 0, sum0(@c)/20, $elig{$s}, join ', ', map { my $t = $_; "$t " . grep { $_->[3] =~ /^$t/ } @{$hit{$s} || []} } qw(part cited sense) }
  open my $h, '>', "$W/sense-hits.tsv"; for my $s (sort keys %hit) { print $h join("\t", $s, @$_[0, 1], $lex{$_->[2]}, $_->[3]), "\n" for @{$hit{$s}} }
  # blind packet: no references, names masked, sets shuffled, one line per Greek word
  { my %lm; $lm{nf $_->[0]} //= "$_->[0] '$_->[1]'" for q_("select lemma,gloss from greek_lemma"); my %gl; push @{$gl{$_->[0]}}, $_->[1] for q_("select lexeme_id,meaning from syriac_gloss");
    my %pn; for my $g (keys %prop) { my $x = $lk{$g} or next; $pn{$_} = 1 for grep { $x->{$_} >= .5 * $sc{$_} } keys %$x }
    my @take = (['OT Torah (from Hebrew)', 9999], ['OT Joshua-Kings (from Hebrew)', 120], ['OT prophets (from Hebrew)', 125], ['Wisdom, 2-4 Macc etc (from Greek)', 150], (map { [$_, 9999] } 'NT gospels', 'NT Acts', 'NT 1 Corinthians', 'NT letters', 'NT later Syriac (2Pet 2-3Jn Jude Rev)'));
    srand(31); my @pk; for my $q (@take) { my @x = shuffle @{$hit{$q->[0]}}; push @pk, map { [$q->[0], @$_] } @x[0..min($q->[1], scalar @x)-1] } @pk = shuffle @pk;
    open my $pf, '>', "$W/packet.tsv"; open my $kf, '>', "$W/key.tsv"; print $kf join("\t", qw(item set verse kind)), "\n"; my $n = 0;
    for my $c (@pk) { my ($set, $k, $g, $y, $r) = @$c; $n++; my ($G, $Y) = @{$v{$k}}[1, 2]; my ($i) = grep { $G->[$_][1] eq $g } 0..$#$G; my ($j) = grep { $Y->[$_][1] eq $y } 0..$#$Y;
      my $gc = join ' ', map { $prop{$G->[$_][1]} ? '[name]' : $_ == $i ? "*$G->[$_][2]*" : $G->[$_][2] } max(0, $i-5)..min($#$G, $i+5); my $sc = join ' ', map { $pn{$Y->[$_][1]} ? '[name]' : $_ == $j ? "*$Y->[$_][0]*" : $Y->[$_][0] } max(0, $j-5)..min($#$Y, $j+5);
      print $pf join("\t", $n, $gc, $lm{$g} // $g, $sc, "$lex{$y}: " . join('; ', @{$gl{$y} || ['?']})), "\n"; print $kf join("\t", $n, $set, $k, $r), "\n" } print "packet: $n items\n" }
  waitpid $pid, 0; die "spread failed\n" if $?; exit }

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
