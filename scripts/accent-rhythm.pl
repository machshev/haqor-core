#!/usr/bin/env perl
# Are stresses in the Psalms spaced evenly enough to suggest a beat?
# Protocol: doc/accents-rhythm.md. Run from the repository root.
use strict; use warnings; use utf8;
use Unicode::Normalize; use List::Util qw(sum shuffle);
binmode STDOUT, ':utf8';
my %opt = map { $_ => 1 } @ARGV; srand(20261227);
my ($SHUF, $BOOT, $A) = (200, 10_000, 0.0125);
my ($MAX) = (map({ /^--max=(\d+)$/ } @ARGV), 6);

my %PROSE = map { $_ => 1 } qw(Gen Exod Lev Num Deut Josh Judg Ruth 1Sam 2Sam 1Kgs 2Kgs 1Chr 2Chr Ezra Neh Esth);
my %SONG = map { $_ => 1 } qw(Gen.49 Exod.15 Num.21 Num.23 Num.24 Deut.32 Deut.33 Judg.5 1Sam.2 2Sam.1 2Sam.22 2Sam.23 1Chr.16);
sub group { my ($b, $c, $v) = @_;
  if ($b eq 'Ps') { return $v == 1 || ($v == 2 && $c =~ /^(51|52|54|60)$/) ? undef : 'Psalms' }
  return 'poetry' if $b eq 'Lam' || $b eq 'Song' || ($b eq 'Isa' && $c >= 40 && $c <= 55);
  return "Proverbs" if $opt{"--after"} && $b eq "Prov" && $c >= 10;
  return "Job" if $opt{"--after"} && $b eq "Job" && $c >= 4 && $c <= 41;
  return $PROSE{$b} && !$SONG{"$b.$c"} ? 'prose' : undef }

my $M = qr{[^\x{05D0}-\x{05EA}]*};
# Accents written on the stressed syllable, and those fixed to the word's edge.
my $ON = qr/[\x{0591}\x{0593}-\x{0598}\x{059B}\x{059C}\x{059E}\x{059F}\x{05A1}\x{05A3}-\x{05A8}\x{05AA}\x{05A2}\x{05AC}]/;
# Syllables of one word, and the (0-based) stressed one if the accent shows it.
sub word { my ($t, $final) = @_; my $s = NFD($t);
  my $name = $s =~ /\x{05D9}$M\x{05D4}$M\x{05D5}$M\x{05D4}$M$/;
  my @cl = $s =~ /([\x{05D0}-\x{05EA}]$M)/g; my ($n, $prev, $st, $shw) = (0, 1, undef, 0);
  if ($name) { splice @cl, -4 }
  for my $i (0 .. $#cl) { my $c = $cl[$i];
    my $vow = $c =~ /[\x{05B4}-\x{05BB}\x{05C7}]/ || ($c =~ /^\x{05D5}/ && $c =~ /\x{05BC}/ && ($i == 0 || !$prev));
    my $light = $opt{'--shewa'} && !$vow && ($c =~ /[\x{05B1}-\x{05B3}]/ || ($c =~ /\x{05B0}/ && $i < $#cl && ($i == 0 || $shw || $c =~ /\x{05BC}/)));
    $shw = $c =~ /\x{05B0}/ ? 1 : 0; $prev = $vow || $c =~ /[\x{05B0}-\x{05B3}]/;
    $n++ if $vow || $light;
    my $hit = $c =~ $ON || ($final && $c =~ /\x{05BD}/);
    # The vowel may be written on a following vav (sho in qodsho); otherwise a
    # mark on a letter without a vowel belongs to the syllable before it.
    my $ahead = $hit && !$vow && $c !~ /[\x{05B0}-\x{05B3}]/ && $i < $#cl && $cl[$i + 1] =~ /^\x{05D5}/ && $cl[$i + 1] =~ /[\x{05B9}\x{05BA}\x{05BC}]/;
    $st = $ahead ? $n : $n ? $n - 1 : 0 if $hit; }
  if ($name) { $n += 2; $st = $n - 1 }
  $n ||= 1; return ($n, $st) }
sub bare { my $s = NFD($_[0]); $s =~ s/[\x{0591}-\x{05AF}\x{05BD}\x{05BF}\x{05C0}\x{05C3}-\x{05C5}\x{034F}\x{200D}]//g; $s }

my (@raw, %known, %lem);
for my $f (glob 'src_texts/morphhb/wlc/*.xml') { next if $f =~ /VerseMap/;
  open my $h, '<:utf8', $f or die "$f: $!"; my $x = do { local $/; <$h> };
  while ($x =~ m{<verse osisID="(\w+)\.(\d+)\.(\d+)">(.*?)</verse>}sg) { my ($b, $c, $v, $t) = ($1, $2, $3, $4);
    $t =~ s{<w [^>]*type="x-ketiv"[^>]*>.*?</w>}{}sg;
    $t =~ s{<note[^>]*>(.*?)</note>}{ join '', $1 =~ m{<rdg type="x-qere">(.*?)</rdg>}sg }sge;
    if ($b eq 'Ps') { $lem{$c} = 1 while $t =~ /lemma="(?:\w+\/)*(?:8596|4234|6767|2689)\b/g; }
    my @w; while ($t =~ m{<w [^>]*>(.*?)</w>|<seg type="x-(maqqef)">}sg) {
      if (defined $2) { $w[-1][1] = 1 if @w; next } my $s = $1; $s =~ s/<[^>]+>//g; $s =~ s{/}{}g; push @w, [$s, 0] }
    next unless @w;
    for my $i (0 .. $#w) { my ($n, $st) = word($w[$i][0], $i == $#w); push @{ $w[$i] }, $n, $st; $known{ bare($w[$i][0]) }{ $n - 1 - $st }++ if defined $st }
    push @raw, [$b, $c, $v, \@w] if group($b, $c, $v) } }

my (%G, %how, %show);
for my $r (@raw) { my ($bk, $c, $v, $w) = @$r; my $g = group($bk, $c, $v); my (@line, $pre, $open); $pre = 0; my @lines;
  for my $i (0 .. $#$w) { my ($t, $mq, $n, $st) = @{ $w->[$i] };
    if (($mq && !$opt{"--split"}) || ($t !~ /[\x{0591}-\x{05AE}]/ && $i < $#$w && !($opt{"--split"} && $mq))) { $pre += $n; next }
    if (defined $st) { $how{$g}{accent}++ }
    elsif (my $k = $known{ bare($t) }) { my ($e) = sort { $k->{$b} <=> $k->{$a} || $a <=> $b } keys %$k; $st = $n - 1 - $e; $st = 0 if $st < 0; $how{$g}{same_word}++ }
    else { $st = $n - 1; $how{$g}{last}++ }
    push @line, [$pre + $st, $n - 1 - $st]; $pre = 0;
    if ($t =~ /\x{0591}/) { push @lines, [@line]; @line = () } }
  next unless @lines == 1 && @line; push @lines, [@line];
  $show{"$bk.$c.$v"} = join ' | ', map { join ' ', map { ('.' x $_->[0]) . 'X' . ('.' x $_->[1]) } @$_ } @lines;
  push @{ $G{$g}{"$bk.$c"} }, @lines }

sub gaps { my ($l) = @_; map { $l->[$_ - 1][1] + 1 + $l->[$_][0] } 1 .. $#$l }
sub shuffled { my ($ls) = @_; my @mid = shuffle map { @$_[0 .. $#$_ - 1] } @$ls; my @end = shuffle map { $_->[-1] } @$ls;
  map { [splice(@mid, 0, $#$_), shift @end] } @$ls }
sub ss { return 0 unless @_; my $m = sum(@_) / @_; sum(map { ($_ - $m)**2 } @_) }
sub quant { my ($a, $q) = @_; $a->[int($q * $#$a + 0.5)] }
# Per chapter: spread of the real intervals, and the mean over shuffles.
sub spacing { my ($ch, $plant) = @_; my @o;
  for my $k (sort keys %$ch) { my @l = grep { @$_ >= 2 && @$_ <= $MAX } @{ $ch->{$k} }; next if @l < 4;
    if ($plant) { my $mean = do { my @g = map { gaps($_) } @l; sum(@g) / @g };
      @l = map { my $l = $_; my @try = map { [shuffle(@$l[0 .. $#$l - 1]), $l->[-1]] } 1 .. 3;
        my ($best) = sort { $a->[0] <=> $b->[0] } map { my $t = $_; [sum(map { ($_ - $mean)**2 } gaps($t)), $t] } @try; $best->[1] } @l }
    my @g = map { gaps($_) } @l; my $s = 0; $s += ss(map { gaps($_) } shuffled(\@l)) / $SHUF for 1 .. $SHUF;
    push @o, [ss(@g), $s, scalar @g, sum(@g) / @g, $k] } @o }
sub red { my ($x, $y) = (0, 0); $x += $_->[0], $y += $_->[1] for @_; 100 * (1 - sqrt($x / $y)) }
sub boot { my ($f, @sets) = @_; my @b = sort { $a <=> $b } map { $f->(map { my $s = $_; [map { $s->[rand @$s] } @$s] } @sets) } 1 .. $BOOT;
  ($f->(@sets), quant(\@b, $A / 2), quant(\@b, 1 - $A / 2)) }
sub verdict { my ($e, $lo, $hi) = @_; return $e >= 5 ? 'Supported' : 'Real but small' if $lo > 0; return 'Opposed' if $hi < 0;
  $lo > -5 && $hi < 5 ? 'No audible effect' : 'Unsettled' }

if ($opt{'--check'}) {
  print "$_  $show{$_}\n" for grep { $show{$_} } qw(Ps.23.2 Ps.23.4 Ps.114.2 Ps.114.4 Ps.117.2 Gen.1.1 Gen.1.4 Gen.22.3);
  for my $g (sort keys %G) { my $t = sum(values %{ $how{$g} }); printf "%-7s %d chapters, %d lines; stress from accent %.1f%%, same word elsewhere %.1f%%, last syllable %.1f%%\n", $g,
    scalar keys %{ $G{$g} }, scalar(map { @$_ } values %{ $G{$g} }), map { 100 * ($how{$g}{$_} // 0) / $t } qw(accent same_word last) }
  for (["qodsho", "\x{05E7}\x{05B8}\x{05D3}\x{05B0}\x{05E9}\x{05C1}\x{0591}\x{05D5}\x{05B9}", "2,1"], ["melekh", "\x{05DE}\x{05B6}\x{0591}\x{05DC}\x{05B6}\x{05DA}\x{05B0}", "2,0"], ["shamru", "\x{05E9}\x{05C1}\x{05B8}\x{05DE}\x{05B0}\x{05E8}\x{0591}\x{05D5}\x{05BC}", "2,1"], ["qamu", "\x{05E7}\x{05B8}\x{05A3}\x{05DE}\x{05D5}\x{05BC}", "2,0"], ["the name", "\x{05D9}\x{05B0}\x{05D4}\x{05D5}\x{05B8}\x{0591}\x{05D4}", "2,1"]) {
    my $got = join ",", word($_->[1], 0); print "$_->[0]: $got ", $got eq $_->[2] ? "ok" : "WRONG, want $_->[2]", "\n" }
  my @p = spacing($G{Psalms}, 1); printf "planted beat: spread reduced %.1f%% (%.1f to %.1f)\n", boot(sub { red(@{ $_[0] }) }, \@p); exit }

# Added after the first results: other explanations for B1 and B2.
if ($opt{"--after"}) {
  printf "lines of 2 to %d beats, joined words %s\n", $MAX, $opt{"--split"} ? "counted as separate beats" : "kept as one beat"; my %s;
  for my $g (qw(Psalms Job Proverbs prose poetry)) { my @s = @{ $s{$g} = [spacing($G{$g})] };
    my (%r, %q, $nr, $nq); for my $ls (values %{ $G{$g} }) { my @l = grep { @$_ >= 2 && @$_ <= $MAX } @$ls; next if @l < 4;
      for (map { gaps($_) } @l) { $r{ $_ > 4 ? 4 : $_ }++; $nr++ } for (1 .. 20) { for (map { gaps($_) } shuffled(\@l)) { $q{ $_ > 4 ? 4 : $_ }++; $nq++ } } }
    printf "  %-8s %+.1f%% (%.1f to %.1f); intervals real/shuffled: %s\n", $g, boot(sub { red(@{ $_[0] }) }, \@s),
      join ", ", map { sprintf "%s %.1f/%.1f%%", $_ == 4 ? "4+" : $_, 100 * ($r{$_} // 0) / $nr, 100 * ($q{$_} // 0) / $nq } 1 .. 4 }
  for my $g (qw(prose Job Proverbs)) { printf "  Psalms less %-8s %+.1f points (%.1f to %.1f)\n", $g, boot(sub { red(@{ $_[0] }) - red(@{ $_[1] }) }, $s{Psalms}, $s{$g}) }
  exit }
print $opt{'--shewa'} ? "Vocal shewa and hatef counted\n\n" : "Full vowels only\n\n"; my %S;
for my $g (qw(Psalms prose poetry)) { $S{$g} = [spacing($G{$g})]; my @s = @{ $S{$g} }; my $n = sum(map { $_->[2] } @s);
  printf "%-7s mean interval %.2f syllables, spread %.2f; reduction against shuffles %+.1f%% (%.1f to %.1f)\n", $g, sum(map { $_->[2] * $_->[3] } @s) / $n,
    sqrt(sum(map { $_->[0] } @s) / $n), boot(sub { red(@{ $_[0] }) }, \@s) }
my @b1 = boot(sub { red(@{ $_[0] }) }, $S{Psalms}); printf "\nB1 even spacing in the Psalms: %+.1f%% (%.1f to %.1f) => %s\n", @b1, verdict(@b1);
my @b2 = boot(sub { red(@{ $_[0] }) - red(@{ $_[1] }) }, $S{Psalms}, $S{prose}); printf "B2 Psalms less prose: %+.1f points (%.1f to %.1f) => %s\n", @b2, verdict(@b2);

# Line lengths: spread within chapters against lines shared out at random.
my %L; for my $g (keys %G) { for my $k (sort keys %{ $G{$g} }) { my @n = map { scalar @$_ } @{ $G{$g}{$k} }; next if @n < 4; push @{ $L{$g} }, [ss(@n), scalar @n, sum(@n), sum(map { $_**2 } @n)] } }
my $lin = sub { my ($w, $n, $s, $q, $k) = (0) x 5; for (@{ $_[0] }) { $w += $_->[0]; $n += $_->[1]; $s += $_->[2]; $q += $_->[3]; $k++ } 100 * (1 - sqrt(($w / ($n - $k)) / (($q - $s * $s / $n) / ($n - 1)))) };
print "\n"; for my $g (qw(Psalms prose poetry)) { my @l = @{ $L{$g} }; my $n = sum(map { $_->[1] } @l); my $m = sum(map { $_->[2] } @l) / $n; my %h; $h{ scalar @$_ }++ for map { @$_ } values %{ $G{$g} };
  my $t = sum(values %h); my ($top) = sort { $h{$b} <=> $h{$a} } keys %h;
  printf "%-7s %.2f beats a line, spread within chapter %.0f%% of that; %d beats commonest (%.0f%%); chapter steadiness %+.1f%% (%.1f to %.1f)\n", $g, $m,
    100 * sqrt(sum(map { $_->[0] } @l) / ($n - @l)) / $m, $top, 100 * $h{$top} / $t, boot($lin, \@l) }
my @p3 = boot($lin, $L{Psalms}); my @b3 = boot(sub { $lin->($_[0]) - $lin->($_[1]) }, $L{Psalms}, $L{prose});
my $v = verdict(@b3); $v = verdict(@p3) if $v =~ /Supported|small/ && verdict(@p3) !~ /Supported/;
printf "B3 steady lines, Psalms less prose: %+.1f points (%.1f to %.1f) => %s\n", @b3, $v;

my (@in, @out); for (@{ $S{Psalms} }) { my ($c) = $_->[4] =~ /(\d+)/; my $cv = 100 * sqrt($_->[0] / $_->[2]) / $_->[3]; if ($lem{$c} || ($c >= 120 && $c <= 134)) { push @in, $cv } else { push @out, $cv } }
my $mean = sub { sum(@_) / @_ }; my $d = $mean->(@in) - $mean->(@out); my @all = (@in, @out); my $tot = sum(@all); my $hit = 0;
for (1 .. 100_000) { my $s = 0; for my $i (0 .. $#in) { my $j = $i + int rand(@all - $i); @all[$i, $j] = @all[$j, $i]; $s += $all[$i] } $hit++ if abs($s / @in - ($tot - $s) / @out) >= abs($d) - 1e-9 }
my $p = ($hit + 1) / 100_001;
printf "\nB4 movement and instruments: %d psalms, spread %.1f%% of the mean interval; other %d psalms %.1f%%; p=%.3f => %s\n", scalar @in, $mean->(@in), scalar @out, $mean->(@out), $p,
  $p < $A ? ($d < 0 ? (-100 * $d / $mean->(@out) >= 5 ? 'Supported' : 'Real but small') : 'Opposed') : 'Unsettled';
