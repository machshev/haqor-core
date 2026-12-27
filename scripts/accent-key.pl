#!/usr/bin/env perl
# Rank Haïk-Vantoura's accent key among every possible key.
# Protocol: doc/accents-key.md. Run from the repository root.
use strict; use warnings; use utf8;
use Unicode::Normalize; use List::Util qw(sum min max);
binmode STDOUT, ':utf8';
my %opt = map { $_ => 1 } @ARGV;

my @PROSE = qw(darga tevir silluq merkha tipeha atnah munah mahpakh);
my %PIDX = map { $PROSE[$_] => $_ } 0 .. 7;
my @HERS = (-2 .. 5);
# Poetic signs share the prose index; galgal sits where tevir does.
my %COMMON = ("\x{05BD}" => 2, "\x{05A5}" => 3, "\x{0596}" => 4, "\x{0591}" => 5, "\x{05A3}" => 6, "\x{05A4}" => 7);
my @SIGN = ({ %COMMON, "\x{05A7}" => 0, "\x{059B}" => 1, "\x{059A}" => 7 },
            { %COMMON, "\x{05AD}" => 4, "\x{05AA}" => 1, "\x{05A2}" => 1 });

sub poetic {
  my ($b, $c, $v) = @_;
  return 1 if $b eq 'Ps' || $b eq 'Prov';
  return 0 if $b ne 'Job';
  return ($c > 3 || ($c == 3 && $v >= 2)) && ($c < 42 || ($c == 42 && $v <= 6)) ? 1 : 0;
}

my (@V, %V);
for my $f (glob 'src_texts/morphhb/wlc/*.xml') {
  next if $f =~ /VerseMap/;
  open my $h, '<:utf8', $f or die "$f: $!"; my $x = do { local $/; <$h> };
  while ($x =~ m{<verse osisID="(\w+)\.(\d+)\.(\d+)">(.*?)</verse>}sg) {
    my ($b, $c, $v, $t) = ($1, $2, $3, $4);
    $t =~ s{<w [^>]*type="x-ketiv"[^>]*>.*?</w>}{}sg;
    $t =~ s{<note[^>]*>(.*?)</note>}{ join '', $1 =~ m{<rdg type="x-qere">(.*?)</rdg>}sg }sge;
    my @w = map { s/<[^>]+>//gr =~ s{/}{}gr } $t =~ m{<w [^>]*>(.*?)</w>}sg;
    next unless @w;
    my $r = { b => $b, c => $c, v => $v, p => poetic($b, $c, $v), w => \@w };
    sing($r); push @V, $r; $V{"$b.$c.$v"} = $r;
  }
}

# Give every syllable and every word the sign that governs it.
sub sing {
  my ($r) = @_; my $S = $SIGN[ $r->{p} ]; my $now = 2; my (@syl, @end, @seq, $half);
  my $last = $#{ $r->{w} };
  for my $wi (0 .. $last) {
    my $s = NFD($r->{w}[$wi]); my $m = qr{[^\x{05D0}-\x{05EA}]*};
    my @cl = $s =~ /([\x{05D0}-\x{05EA}]$m)/g; my $prev = 1;
    # The last meteg-shaped mark of the verse is the silluq proper.
    my $fin = -1; if ($wi == $last) { $cl[$_] =~ /\x{05BD}/ and $fin = $_ for 0 .. $#cl }
    for my $i (0 .. $#cl) {
      my $c = $cl[$i];
      # Where silluq shares a syllable with another sign it is sung last.
      my @s = sort { ($a eq "\x{05BD}") <=> ($b eq "\x{05BD}") } grep { exists $S->{$_} } split //, $c;
      for my $q (@s) {
        next if $q eq "\x{05BD}" && $opt{'--final'} && $i != $fin;
        $now = $S->{$q}; push @seq, $now;
      }
      my $vow = $c =~ /[\x{05B4}-\x{05BB}\x{05C7}]/ || ($c =~ /^\x{05D5}/ && $c =~ /\x{05BC}/ && ($i == 0 || !$prev));
      $prev = $vow || $c =~ /[\x{05B0}-\x{05B3}]/;
      push @syl, $now if $vow;
    }
    push @end, $now; $half = @syl if !defined $half && $s =~ /\x{0591}/;
  }
  @$r{qw(syl end seq half)} = (\@syl, \@end, \@seq, $half);
}

if ($opt{'--check'}) {
  my @n = qw(C D E F G A B C');
  for my $v (1 .. 8) { my $r = $V{"Ps.114.$v"}; my @s = map { $n[$_] } @{ $r->{syl} };
    print "Ps 114:$v  @s[0 .. $r->{half} - 1] | @s[$r->{half} .. $#s]   ", join(' ', @{ $r->{w} }), "\n" }
  my %n; for my $r (@V) { $n{ $r->{p} }{$_}++ for @{ $r->{seq} } }
  for my $p (0, 1) { print $p ? 'poetic' : 'prose', ': ', join(', ', map { ($p && $_ == 1 ? 'galgal' : $PROSE[$_]) . " " . ($n{$p}{$_} // 0) } 0 .. 7), "\n" }
  printf "psalm verses without atnah: %d\n", scalar grep { $_->{b} eq 'Ps' && !defined $_->{half} } @V;
  exit;
}

sub perms { my ($done, @rest) = @_; return [@$done] unless @rest;
  map { my $i = $_; perms([@$done, $rest[$i]], @rest[grep { $_ != $i } 0 .. $#rest]) } 0 .. $#rest }
my @K8 = perms([], @HERS);
my @K7 = map { [undef, @$_] } perms([], -1 .. 5);

# Mean distance for a table of sign-pair counts under a key.
sub pairs { my ($t) = @_; my %u; for my $k (keys %$t) { my ($a, $b) = split /,/, $k; next if $a == $b; $u{ $a < $b ? "$a,$b" : "$b,$a" } += $t->{$k} }
  my $n = sum(0, values %$t) || 1; return map { [split(/,/), $u{$_} / $n] } sort keys %u }
sub score { my ($k, $p) = @_; my $s = 0; $s += abs($k->[$_->[0]] - $k->[$_->[1]]) * $_->[2] for @$p; $s }
sub place { my ($p, $keys) = @_; my $h = score(\@HERS, $p); my ($n, $sum, $best) = (0, 0, 1e9);
  for my $k (@$keys) { my $s = score($k, $p); $n++ if $s <= $h + 1e-9; $sum += $s; $best = $s if $s < $best }
  return ($h, 100 * $n / @$keys, $sum / @$keys, $best) }
sub show { my ($name, $t, $keys) = @_; my ($h, $pl, $avg, $best) = place([pairs($t)], $keys);
  printf "%-34s hers %.3f, mean key %.3f, best %.3f; place %.2f%%\n", $name, $h, $avg, $best, $pl; $pl }

print $opt{'--final'} ? "Verse-final silluq only\n\n" : "Every silluq-shaped mark counted\n\n";
my (@K1, @TW);
print "K1 smoothness (not evidence for the key)\n";
for my $p (0, 1) { my %t;
  for my $r (grep { $_->{p} == $p } @V) { my $s = $r->{seq}; for my $i (1 .. $#$s) { $t{"$s->[$i-1],$s->[$i]"}++ if $s->[$i - 1] != $s->[$i] } }
  $K1[$p] = [pairs(\%t)];
  show($p ? '  Psalms, Proverbs, Job' : '  prose books', \%t, $p ? \@K7 : \@K8) }

sub words { my ($spec) = @_; my ($b, $c1, $v1, $c2, $v2) = $spec =~ /^(\w+) (\d+):(\d+)-(\d+):(\d+)$/ or die $spec; my @o;
  for my $r (grep { $_->{b} eq $b } @V) { my $k = $r->{c} * 1000 + $r->{v}; next if $k < $c1 * 1000 + $v1 || $k > $c2 * 1000 + $v2;
    for my $i (0 .. $#{ $r->{w} }) { push @o, [$r->{w}[$i] =~ s/[^\x{05D0}-\x{05EA}]//gr, $r->{end}[$i]] } } @o }
sub align { my ($x, $y) = @_; my @a = words($x); my @b = words($y); my @L = map { [(0) x (@b + 1)] } 0 .. @a;
  for my $i (reverse 0 .. $#a) { my ($li, $ln) = @L[$i, $i + 1]; for my $j (reverse 0 .. $#b) {
    $li->[$j] = $a[$i][0] eq $b[$j][0] ? 1 + $ln->[$j + 1] : max($ln->[$j], $li->[$j + 1]) } }
  my ($i, $j, %t, $same) = (0, 0); my $n = 0;
  while ($i < @a && $j < @b) { if ($a[$i][0] eq $b[$j][0]) { $t{"$a[$i][1],$b[$j][1]"}++; $n++; $same++ if $a[$i][1] == $b[$j][1]; $i++; $j++ }
    elsif ($L[$i + 1][$j] >= $L[$i][$j + 1]) { $i++ } else { $j++ } }
  printf "  %-24s %-24s %4d words matched, %3.0f%% on the same sign\n", $x, $y, $n, 100 * ($same // 0) / ($n || 1); \%t }
sub twins { my ($name, @pr) = @_; print "\n$name\n"; my @t = map { align(@$_) } @pr;
  my $add = sub { my %s; for my $t (@_) { $s{$_} += $t->{$_} for keys %$t } \%s };
  push @TW, [$name, [pairs($add->(@t))]];
  my $pl = show('  all together', $add->(@t), \@K8);
  my @lo = map { my $d = $_; (place([pairs($add->(@t[grep { $_ != $d } 0 .. $#t]))], \@K8))[1] } 0 .. $#t;
  printf "  leaving out one pair at a time: place %.2f%% to %.2f%%\n", min(@lo), max(@lo);
  print '  => ', $pl <= 1 ? 'PASS' : 'fail', "\n" }
twins('K2 twin passages, prose books', ['2Kgs 18:13-20:19', 'Isa 36:1-39:8'], ['2Kgs 24:18-25:30', 'Jer 52:1-52:34'],
  ['2Sam 7:1-7:29', '1Chr 17:1-17:27'], ['1Kgs 8:12-8:50', '2Chr 6:1-6:42'], ['1Kgs 10:1-10:29', '2Chr 9:1-9:31'],
  ['1Kgs 22:1-22:35', '2Chr 18:1-18:34'], ['2Kgs 22:1-23:3', '2Chr 34:1-34:33'], ['2Sam 24:1-24:25', '1Chr 21:1-21:30'],
  ['Isa 2:2-2:4', 'Mic 4:1-4:3'], ['Ezra 2:1-2:70', 'Neh 7:1-7:72']);
twins('K3 the same song under both systems', ['2Sam 22:1-22:51', 'Ps 18:1-18:51'], ['1Chr 16:8-16:22', 'Ps 105:1-105:15'], ['1Chr 16:23-16:33', 'Ps 96:1-96:13']);

print "\nK4 Psalm 114 and its traditional melody\n";
my %TRAD = (Gregorian => [[4,5,4,4,4,4,3,5,4,3,2], [3,3,3,3,3,3,3,0,2,2,1,0]],
  Lithuanian => [[2,3,4,4,4,5,4,3,2], [3,3,3,3,0,2,1,0]],
  Moroccan => [[4,4,4,3,4,2,3,4,5,4,3], [3,3,3,3,2,1,0,3,2,1,0]]);
sub table { my ($vs, @forms) = @_; my %t; # {sign}{note} => weight, each verse and form equal
  for my $r (@$vs) { my @s = @{ $r->{syl} }; my @h = ([@s[0 .. $r->{half} - 1]], [@s[$r->{half} .. $#s]]);
    for my $f (@forms) { for my $z (0, 1) { my ($h, $m) = ($h[$z], $TRAD{$f}[$z]);
      for my $i (0 .. $#$h) { $t{ $h->[$i] }{ $m->[int(($i + 0.5) / @$h * @$m)] } += 1 / (@s * @$vs * @forms) } } } } \%t }
sub fit { my ($k, $t) = @_; my $b = 1e9; # best whole shift up or down
  for my $sh (-6 .. 6) { my $s = 0; for my $q (keys %$t) { my $n = $k->[$q] + $sh; my $u = $t->{$q}; $s += abs($n - $_) * $u->{$_} for keys %$u } $b = $s if $s < $b } $b }
sub usable { grep { defined $_->{half} && $_->{half} > 0 && $_->{half} < @{ $_->{syl} } } @_ }
my @ps = usable(map { $V{"Ps.114.$_"} } 1 .. 8); my $pl4;
for my $f ([sort keys %TRAD], map { [$_] } sort keys %TRAD) { my $t = table(\@ps, @$f); my $h = fit(\@HERS, $t);
  my @s = map { fit($_, $t) } @K7; my $pl = 100 * (grep { $_ <= $h + 1e-9 } @s) / @s; $pl4 //= $pl;
  printf "  %-12s hers %.3f, mean key %.3f, best %.3f; place %.2f%%\n", @$f > 1 ? 'all forms' : $f->[0], $h, sum(@s) / @s, min(@s), $pl }
my %fit; for my $c (1 .. 150) { my @v = usable(grep { $_->{b} eq 'Ps' && $_->{c} == $c } @V); $fit{$c} = fit(\@HERS, table(\@v, sort keys %TRAD)) if @v >= 3 }
my $better = grep { $fit{$_} <= $fit{114} + 1e-9 } keys %fit; my $share = 100 * $better / keys %fit;
printf "  under her key, Ps 114 is number %d of %d psalms for closeness to the melody (top %.0f%%)\n", $better, scalar keys %fit, $share;
print '  => ', $pl4 > 1 ? 'fail' : $share <= 10 ? 'PASS' : 'generic', "\n";

# Added after the first results: do the near misses only repeat K1?
print "\nAfter the fact: her key against keys that are also smooth\n";
my @s8 = map { score($_, $K1[0]) } @K8; my $h8 = score(\@HERS, $K1[0]);
printf "  prose keys at least as smooth as hers: %d of %d\n", scalar(grep { $_ <= $h8 + 1e-9 } @s8), scalar @K8;
my @o8 = sort { $s8[$a] <=> $s8[$b] } 0 .. $#K8;
for my $n (400, 2000) { my @sub = @K8[@o8[0 .. $n - 1]];
  for my $t (@TW) { my ($h, $pl) = place($t->[1], \@sub); printf "  %-38s place among the %d smoothest: %.0f%%\n", $t->[0], $n, $pl } }
my $h7 = score(\@HERS, $K1[1]); my @sm = grep { score($_, $K1[1]) <= $h7 + 1e-9 } @K7;
my $T = table(\@ps, sort keys %TRAD); my $hf = fit(\@HERS, $T);
my $among = sub { my ($name, @k) = @_; printf "  K4 among %-44s %d of %d\n", $name, scalar(grep { fit($_, $T) <= $hf + 1e-9 } @k), scalar @k };
$among->('poetic keys at least as smooth as hers:', @sm);
$among->('keys with silluq, atnah and munah as hers:', grep { $_->[2] == 0 && $_->[5] == 3 && $_->[6] == 4 } @K7);
$among->('keys with silluq and atnah as hers:', grep { $_->[2] == 0 && $_->[5] == 3 } @K7);
