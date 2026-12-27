#!/usr/bin/env perl
# Pace of the accents against the feeling of the words.
# Protocol: doc/accents-pace.md. Run from the repository root.
use strict; use warnings; use utf8;
use Unicode::Normalize; use List::Util qw(sum shuffle max);
binmode STDOUT, ':utf8';
my %opt = map { $_ => 1 } @ARGV;
my ($seed) = map { /^--seed=(\d+)$/ } @ARGV; srand($seed // 20261226);
my ($sets) = map { /^--sets=(\d+)$/ } @ARGV;
my $BOOT = 10_000; my $SETS = $sets // 1000; my $SHUF = 100_000; my $ALPHA = 0.0125;
my $dir = 'src_texts/morphhb';

my %HASTE = map { $_ => 1 } qw(4116 7323 5127 1272 2648);
my %GRIEF = map { $_ => 1 } qw(1058 1065 1832 56 60 5594 4553 6969 5091 5092 584 585 602 603 3015);
my %JOY = map { $_ => 1 } qw(8055 8056 8057 7442 7440 7445 7797 8342 1523 1524 5937 5970 7891);
my @LAMENT = (['2Sam.1:19-27'], ['2Sam.3:33-34'], ['Jer.9:16-21'], ['Ezek.19:1-14'],
  ['Ezek.26:17-18'], ['Ezek.27:3-9', 'Ezek.27:25-36'], ['Ezek.28:12-19'], ['Ezek.32:2-15'],
  ['Amos.5:1-3'], [map { "Lam.$_:1-99" } 1 .. 5]);
my @SONG = map { [$_] } qw(Exod.15:1-18 Num.21:17-18 Judg.5:2-31 1Sam.2:1-10 2Sam.22:2-51
  Isa.12:1-6 Isa.26:1-6 Isa.42:10-13 Zeph.3:14-17 1Chr.16:8-36);

sub slurp { open my $f, '<:utf8', $_[0] or die "$_[0]: $!"; local $/; <$f> }

sub poetic {
  my ($b, $c, $v) = @_;
  return 1 if $b eq 'Ps' || $b eq 'Prov';
  return 0 if $b ne 'Job';
  return ($c > 3 || ($c == 3 && $v >= 2)) && ($c < 42 || ($c == 42 && $v <= 6)) ? 1 : 0;
}
sub excluded {
  my ($b, $c, $v) = @_;
  return ($b eq 'Gen' && $c == 35 && $v == 22) || ($b eq 'Exod' && $c == 20 && $v >= 2 && $v <= 17)
    || ($b eq 'Deut' && $c == 5 && $v >= 6 && $v <= 21);
}

my $VOW = qr/[\x{05B4}-\x{05BB}\x{05C7}]/;
sub syllables {
  my $s = NFD($_[0]); my $m = qr{[^\x{05D0}-\x{05EA}]*};
  # The divine name is two syllables however an edition points it.
  my $name = $s =~ s{\x{05D9}$m\x{05D4}$m\x{05D5}$m\x{05D4}$m}{}g || 0;
  my @cl = $s =~ /([\x{05D0}-\x{05EA}][^\x{05D0}-\x{05EA}]*)/g;
  my ($n, $prev) = (2 * $name, 1);    # $prev: previous consonant already has a vowel sign
  for my $i (0 .. $#cl) {
    my $c = $cl[$i];
    if ($c =~ $VOW) { $n++; $prev = 1 }
    elsif ($c =~ /^\x{05D5}/ && $c =~ /\x{05BC}/ && ($i == 0 || !$prev)) { $n++; $prev = 1 }
    else { $prev = $c =~ /[\x{05B0}-\x{05B3}]/ ? 1 : 0 }
  }
  return $n;
}
my $CONJ = qr/[\x{05A2}-\x{05AA}\x{05AC}]/;
my $ANY = qr/[\x{0591}-\x{05AE}]/;
sub divides {
  my ($t, $poetic) = @_;
  return $poetic ? $t =~ /[\x{0591}\x{0597}\x{059D}\x{05A1}\x{05AD}\x{05AE}]/
                 : $t =~ /[\x{0591}-\x{05A1}\x{05AE}]/;
}

# A verse is a list of words [text, maqqef after, paseq after, morph key].
sub measure {
  my ($words, $poetic) = @_;
  my (@beats, $open);
  for my $w (@$words) {
    if (!$open) { push @beats, { t => '', paseq => 0, last => undef }; }
    my $b = $beats[-1];
    $b->{t} .= $w->[0]; $b->{paseq} ||= $w->[2]; $b->{last} = $w;
    # A word with neither accent nor paseq leans on the next one.
    $open = $w->[1] || ($w->[0] !~ $ANY && !$w->[2]);
  }
  my ($brk, $syl) = (0, 0);
  for my $i (0 .. $#beats) {
    my $b = $beats[$i]; my $t = $b->{t};
    $syl += syllables($t);
    my $d = divides($t, $poetic) || $b->{paseq} || $i == $#beats;
    if ($poetic) {
      # Oleh we-yored: the break falls on the merkha, sometimes a word later.
      $d = 1 if $t =~ /\x{05AB}/ && ($t =~ /\x{05A5}/ || $i == $#beats || $beats[$i + 1]{t} !~ /\x{05A5}/);
      $d = 1 if $i && $beats[$i - 1]{t} =~ /\x{05AB}/ && $beats[$i - 1]{t} !~ /\x{05A5}/ && $t =~ /\x{05A5}/;
    }
    $b->{div} = $d ? 1 : 0; $brk++ if $d;
    $b->{main} = ($i == $#beats || $t =~ /\x{0591}/) ? 1 : 0;
  }
  return { beats => scalar @beats, breaks => $brk, syl => $syl, b => \@beats };
}

my (@V, %V, %lemverses, %verb);
for my $f (glob "$dir/wlc/*.xml") {
  next if $f =~ /VerseMap/;
  my $x = slurp($f);
  while ($x =~ m{<verse osisID="(\w+)\.(\d+)\.(\d+)">(.*?)</verse>}sg) {
    my ($b, $c, $v, $t) = ($1, $2, $3, $4);
    next if excluded($b, $c, $v);
    my (@w, %lem, @q);
    $t =~ s{<w [^>]*type="x-ketiv"[^>]*>.*?</w>}{}sg;
    # Keep the qere, drop every other note.
    $t =~ s{<note[^>]*>(.*?)</note>}{ join '', $1 =~ m{<rdg type="x-qere">(.*?)</rdg>}sg }sge;
    while ($t =~ m{<w ([^>]*)>(.*?)</w>|<seg type="x-(maqqef|paseq)">}sg) {
      if (defined $3) { $w[-1][$3 eq 'maqqef' ? 1 : 2] = 1 if @w; next }
      my ($a, $s) = ($1, $2);
      $s =~ s/<[^>]+>//g; $s =~ s{/}{}g;
      my ($l) = $a =~ /lemma="([^"]*)"/; my ($m) = $a =~ /morph="([^"]*)"/;
      $_ //= '' for $l, $m;
      push @w, [$s, 0, 0, $m];
      my @mp = split m{/}, $m; $mp[0] =~ s/^[HA]// if @mp;
      my ($main) = grep { /^[VNA]/ } @mp; $main //= '';
      for my $p (split m{/}, $l) {
        next unless $p =~ /^(\d+)/; my $k = $1;
        next if $k eq '7891' && $main =~ /^V.[rs]/;
        next if $HASTE{$k} && $main !~ /^V/;
        $lem{$k} = 1;
        $verb{$k}{$main =~ /^V/ ? 'V' : $main =~ /^(?:Nc|A)/ ? 'N' : 'x'}++;
      }
    }
    next unless @w;
    my $r = { b => $b, c => $c, v => $v, p => poetic($b, $c, $v), lem => \%lem, w => \@w };
    push @V, $r; $V{"$b.$c.$v"} = $r;
  }
}

# Pausal forms, always from the text that carries the parsing.
sub form { my $s = NFD($_[0]); $s =~ s/[\x{0591}-\x{05AF}\x{05BD}\x{05BF}\x{05C0}\x{05C3}-\x{05C5}\x{034F}\x{200D}]//g;
  $s =~ s/^([\x{05D0}-\x{05EA}][^\x{05D0}-\x{05EA}]*)/my $h = $1; $h =~ s{\x{05BC}}{} unless $h =~ m{^\x{05D5}}; $h/e; $s }
sub cons { my $s = $_[0]; $s =~ s/[^\x{05D0}-\x{05EA}]//g; $s }
my (%conjf, %conjk, %mainf);
for my $r (@V) {
  $r->{m} = measure($r->{w}, $r->{p});
  for my $b (@{ $r->{m}{b} }) {
    my $w = $b->{last}; my $k = cons($w->[0]) . "|$w->[3]"; my $fk = "$k|" . form($w->[0]);
    if (!$b->{div}) { $conjf{$fk}++; $conjk{$k}++ } elsif ($b->{main}) { $mainf{$fk}++ }
    $b->{k} = $k; $b->{fk} = $fk;
  }
}
for my $r (@V) {
  my $n = grep { !$_->{main} && $_->{div} && ($mainf{ $_->{fk} } // 0) >= 2 && !$conjf{ $_->{fk} } && $conjk{ $_->{k} } } @{ $r->{m}{b} };
  $r->{early} = $n / $r->{m}{beats};
}

if ($opt{'--mapm'}) {
  my $x = slurp("$dir/MAPM/MAPM.xml"); my %seen;
  while ($x =~ m{<verse osisID="([\w.]+)"[^>]*/>(.*?)<verse eID="\1"/>}sg) {
    my ($id, $t) = ($1, $2); my $r = $V{$id} or next;
    $t =~ s{<note.*?</note>}{}sg;
    $t =~ s{<seg type="x-(?:paseq|legarmeh)">.*?</seg>}{ \x{05C0} }sg;
    # Songs are laid out with line and space tags between words.
    $t =~ s{<(?:lb|l|lg|p|row|cell|table|seg type="x-space")\b[^>]*>|</(?:l|lg|p|row|cell|table)>}{ }g;
    $t =~ s/<[^>]+>//g; $t =~ s/\x{05BE}/\x{05BE} /g; $t =~ s/[\x{05C0}|]/ \x{05C0} /g;
    my @w;
    for my $s (split ' ', $t) {
      if ($s eq "\x{05C0}") { $w[-1][2] = 1 if @w; next }
      next unless $s =~ /[\x{05D0}-\x{05EA}]/ && $s =~ /[\x{0591}-\x{05BC}\x{05C7}]/;
      push @w, [$s, $s =~ /\x{05BE}/ ? 1 : 0, 0, ''];
    }
    next unless @w; $r->{m} = measure(\@w, $r->{p}); $r->{early} = 0; $seen{$id} = 1;
  }
  my $n = @V; @V = grep { $seen{"$_->{b}.$_->{c}.$_->{v}"} } @V;
  %V = map { ("$_->{b}.$_->{c}.$_->{v}" => $_) } @V;
  printf "Second edition: %d of %d verses matched by reference\n", scalar @V, $n;
}
for my $r (@V) { $r->{flow} = $r->{m}{syl} / $r->{m}{breaks}; $r->{patter} = $r->{m}{syl} / $r->{m}{beats}; $r->{run} = $r->{m}{beats} / $r->{m}{breaks}; }

if ($opt{'--check'}) {
  printf "%d verses, %d beats, %d breaks, %d syllables\n", scalar @V, map { my $k = $_; sum(map { $_->{m}{$k} } @V) } qw(beats breaks syl);
  for my $id (qw(Gen.1.1 Gen.1.2 Gen.1.5 Isa.1.1 Ps.1.1 Ps.3.1 Ps.42.6 Ps.42.7 Prov.1.8 Job.3.1 Job.18.2)) {
    my $r = $V{$id} or next;
    print "$id p=$r->{p} ", join(' ', map { "$_->{t}(" . syllables($_->{t}) . ')' . ($_->{div} ? ' |' : '') } @{ $r->{m}{b} }), "\n";
  }
  my $none = 0; my $acc = 0; for my $r (@V) { $none++ if grep { $_->{t} !~ $ANY && $_->{t} !~ /\x{05BD}/ } @{ $r->{m}{b} }; }
  print "verses with a beat lacking any accent: $none\n";
  exit if $opt{"--mapm"};    # no parsing there, so no pausal forms
  my %ex; for my $r (@V) { for (@{ $r->{m}{b} }) { $ex{ $_->{fk} }++ if !$_->{main} && $_->{div} && ($mainf{ $_->{fk} } // 0) >= 2 && !$conjf{ $_->{fk} } && $conjk{ $_->{k} } } }
  my @e = (sort { $ex{$b} <=> $ex{$a} } keys %ex)[0 .. 14];
  print "commonest early pausal forms: ", join('; ', map { "$_ x$ex{$_}" } grep { defined } @e), "\n";
  exit;
}

sub mean { @_ ? sum(@_) / @_ : 0 }
# Residuals against other verses with the same number of beats.
sub residuals {
  my ($key, $out, $bybook) = @_;
  my %bin;
  for my $r (@V) { my $g = "$r->{p}|" . ($bybook ? $r->{b} : ''); my $e = $bin{$g}{ $r->{m}{beats} } //= [0, 0]; $e->[0]++; $e->[1] += $r->{$key} }
  for my $r (@V) {
    my $g = $bin{ "$r->{p}|" . ($bybook ? $r->{b} : '') }; my $L = $r->{m}{beats}; undef $r->{$out};
    for my $w (0 .. 3) {
      my ($n, $s) = (-1, -$r->{$key});
      for my $l ($L - $w .. $L + $w) { my $e = $g->{$l} or next; $n += $e->[0]; $s += $e->[1] }
      if ($n >= 5) { $r->{$out} = $r->{$key} - $s / $n; last }
    }
  }
}
for my $k (qw(flow patter early run)) { residuals($k, "r_$k", 1); residuals($k, "g_$k", 0) }
my %avg; for my $p (0, 1) { for my $k (qw(flow patter early run)) { $avg{$p}{$k} = mean(map { $_->{$k} } grep { $_->{p} == $p } @V) } }

sub quant { my ($a, $q) = @_; $a->[int($q * $#$a + 0.5)] }
sub has { my ($r, $set) = @_; for (keys %{ $r->{lem} }) { return 1 if $set->{$_} } 0 }
sub contrast { # chapter resampling; second group may be empty
  my ($A, $B, $k) = @_;
  my %ch; for my $i (0, 1) { for my $r (@{ ($A, $B)[$i] }) { next unless defined $r->{$k}; my $e = $ch{"$r->{b}.$r->{c}"} //= [0, 0, 0, 0]; $e->[2 * $i]++; $e->[2 * $i + 1] += $r->{$k} } }
  my @c = values %ch;
  my $st = sub { my @t = (0) x 4; for my $e (@_) { $t[$_] += $e->[$_] for 0 .. 3 } return undef if !$t[0] || (@$B && !$t[2]); $t[1] / $t[0] - (@$B ? $t[3] / $t[2] : 0) };
  my $est = $st->(@c);
  my @b = sort { $a <=> $b } grep { defined } map { $st->(map { $c[rand @c] } @c) } 1 .. $BOOT;
  return ($est, quant(\@b, $ALPHA / 2), quant(\@b, 1 - $ALPHA / 2), scalar @c);
}
sub verdict {
  my ($est, $lo, $hi, $pass, $sign) = @_;    # percentages
  if ($pass) { return 'Opposed' if $est * $sign < 0; return abs($est) >= 5 ? 'Supported' : 'Real but small' }
  return $lo > -5 && $hi < 5 ? 'No audible effect' : 'Unsettled';
}

my %MARK = (%HASTE, %GRIEF, %JOY);
sub control {
  my ($p, $na, $nb, $kinds) = @_;
  my %by; for my $i (0 .. $#V) { my $r = $V[$i]; next unless $r->{p} == $p && defined $r->{r_flow}; push @{ $by{$_} }, $i for keys %{ $r->{lem} } }
  my @pool = grep { my $l = $_; my $h = $verb{$l}; my ($top) = sort { $h->{$b} <=> $h->{$a} || $a cmp $b } keys %$h;
    !$MARK{$l} && $kinds =~ /$top/ && @{ $by{$l} } >= 3 && @{ $by{$l} } <= 0.5 * max($na, $nb || 0) } sort { $a <=> $b } keys %by;
  my $draw = sub { my ($n) = @_; my %s; for my $l (shuffle @pool) { last if keys %s >= $n; next if keys(%s) + @{ $by{$l} } > 1.2 * $n; $s{$_} = 1 for @{ $by{$l} } } \%s };
  my @d;
  for (1 .. $SETS) {
    my $A = $draw->($na); my $B = $nb ? $draw->($nb) : {};
    my @both = grep { $B->{$_} } keys %$A; delete $A->{$_}, delete $B->{$_} for @both;
    push @d, mean(map { $V[$_]{r_flow} } keys %$A) - ($nb ? mean(map { $V[$_]{r_flow} } keys %$B) : 0);
  }
  @d = sort { $a <=> $b } @d; return (quant(\@d, 0.025), quant(\@d, 0.975), scalar @pool);
}

printf "Mean flow: prose system %.2f, poetic system %.2f syllables per break\n\n", $avg{0}{flow}, $avg{1}{flow};
for my $t (['P1 haste v matched', 0, 1], ['P2 grief v joy', 0, -1], ['P3 grief v joy', 1, -1]) {
  my ($name, $p, $sign) = @$t; my (@A, @B);
  for my $r (grep { $_->{p} == $p } @V) {
    if ($name =~ /haste/) { push @A, $r if has($r, \%HASTE); next }
    my ($g, $j) = (has($r, \%GRIEF), has($r, \%JOY)); push @A, $r if $g && !$j; push @B, $r if $j && !$g;
  }
  my $u = 100 / $avg{$p}{flow};
  my ($e, $lo, $hi, $nc) = contrast(\@A, \@B, 'r_flow');
  my ($cl, $ch, $np) = control($p, scalar @A, scalar @B, @B ? 'VN' : 'V');
  my $pass = ($lo > 0 || $hi < 0) && ($e < $cl || $e > $ch);
  printf "%s: %d v %d verses, %d chapters\n  flow %+.1f%% (%.1f to %.1f); random words %.1f to %.1f (pool %d) => %s\n", $name, scalar @A, scalar @B, $nc,
    map({ $_ * $u } $e, $lo, $hi, $cl, $ch), $np, verdict($e * $u, $lo * $u, $hi * $u, $pass, $sign);
  printf "  mean beats per verse %.1f v %.1f\n", mean(map { $_->{m}{beats} } @A), mean(map { $_->{m}{beats} } @B);
  # "run" (beats per break) was added after the first results.
  for my $k (qw(patter early run)) { next if $k eq "early" && $opt{"--mapm"}; my ($x, $l, $h) = contrast(\@A, \@B, "r_$k"); printf "  %s %+.1f%% (%.1f to %.1f)\n", $k, map { 100 * $_ / $avg{$p}{$k} } $x, $l, $h }
  # Each group against its own matched verses, for reading the contrast.
  if (@B) { printf "  grief alone %+.1f%%, joy alone %+.1f%%\n", map { my $g = $_; $u * mean(grep { defined } map { $_->{r_flow} } @$g) } \@A, \@B }
}

sub passage { my @r; for (@{ $_[0] }) { my ($b, $c, $f, $t) = /^(\w+)\.(\d+):(\d+)-(\d+)$/ or die $_; push @r, grep { defined } map { $V{"$b.$c.$_"} } $f .. $t } @r }
print "\nP4 passages, flow against prose-system verses of equal length\n";
my (@val, @n, %sec); my $u = 100 / $avg{0}{flow};
for my $i (0, 1) { for my $ps (@{ (\@LAMENT, \@SONG)[$i] }) {
  my @r = passage($ps); my $m = $u * mean(grep { defined } map { $_->{g_flow} } @r);
  push @{ $val[$i] }, $m; for my $k (qw(patter early)) { push @{ $sec{$k}[$i] }, 100 / ($avg{0}{$k} || 1) * mean(grep { defined } map { $_->{"g_$k"} } @r) }
  printf "  %-7s %-14s %3d verses %+6.1f%%\n", $i ? 'song' : 'lament', $ps->[0], scalar @r, $m } }
my $est = mean(@{ $val[0] }) - mean(@{ $val[1] });
my @all = (@{ $val[0] }, @{ $val[1] }); my $na = @{ $val[0] }; my $hit = 0;
for (1 .. $SHUF) { my @s = shuffle @all; $hit++ if abs(mean(@s[0 .. $na - 1]) - mean(@s[$na .. $#s])) >= abs($est) - 1e-9 }
my $pv = ($hit + 1) / ($SHUF + 1);
my @b = sort { $a <=> $b } map { my @d = map { my $g = $_; mean(map { $g->[rand @$g] } @$g) } @val; $d[0] - $d[1] } 1 .. $BOOT;
my ($lo, $hi) = (quant(\@b, $ALPHA / 2), quant(\@b, 1 - $ALPHA / 2));
printf "  lament - song %+.1f%% (%.1f to %.1f), p=%.4f => %s\n", $est, $lo, $hi, $pv, verdict($est, $lo, $hi, $pv < $ALPHA, -1);
for my $k (qw(patter early)) { next if $k eq 'early' && $opt{'--mapm'}; printf "  %s: laments %+.1f%%, songs %+.1f%%\n", $k, map { mean(@$_) } @{ $sec{$k} } }

print "\nThe same song under two systems (raw)\n";
for (['2Sam.22:2-51'], ['Ps.18:3-51']) { my @r = passage($_);
  my ($s, $k, $bt) = map { my $x = $_; sum(map { $_->{m}{$x} } @r) } qw(syl breaks beats);
  printf "  %-13s %d syllables, %d beats, %d breaks: %.2f syllables per break\n", $_->[0], $s, $bt, $k, $s / $k }
