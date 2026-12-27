#!/usr/bin/env perl
# See doc/accents-names.md. Prints a judge's question, or scores the ratings.
use strict; use warnings; use utf8; use JSON::PP; use List::Util qw(sum shuffle max);
binmode STDOUT, ':utf8';
my @sign = qw(pashta geresh zaqef revia pazer zarqa segolta telisha qarne-para shalshelet oleh iluy);
my %set = (
  N1 => ['stretching out', 'driving out', 'upright', 'lying down', 'scattering', 'throwing, sprinkling',
    'cluster of grapes', 'plucking off', 'horns of a cow', 'chain', 'going up', 'raising up'],
  N2 => ['stretcher', 'expulsion', 'rising', 'crouching', 'dispersing', 'spurt',
    'cluster', 'pulling away', 'horns of a cow', 'chain', 'ascending and descending', 'elevation'],
  N3 => ['a single stroke leaning to the left, like a backslash', 'a single stroke leaning to the right, like a forward slash',
    'two dots, one directly above the other', 'one small diamond-shaped dot', 'a short upright stroke topped by a half-circle open at the top',
    'a letter S lying on its side', 'three dots in a triangle, one above and two below',
    'a small circle at the upper left with a tail slanting down to the right',
    'two small circles with tails, mirror images of each other, their tails joined', 'an upright zigzag with three teeth',
    'an angle bracket pointing left, like a less-than sign', 'a right-angled corner, like a back-to-front L']);
my @figure = ('one note, 1 step above', 'one note, 2 steps above', 'one note, 1 step below', 'two notes: the held note again, then 1 step below',
  'two notes: 2 steps above, then 1 step above', 'two notes: 1 step below, then 1 step above',
  'three notes: 1 step below, the held note, 1 step below', 'three notes: 1, 2, then 3 steps above',
  'seven notes: 3, 2, 1 steps above, the held note, then 1, 2, 3 steps above',
  'three notes: 2 steps below, a half-step higher, then 1 step below', 'two notes: 3 steps above, then the held note', 'one note, 4 steps above');
sub order { my ($set, $seed) = @_; srand($seed * 1000 + substr($set, 1)); ([shuffle 0 .. 11], [shuffle 0 .. 11]) }
if (@ARGV && $ARGV[0] eq '--prompt') { my (undef, $s, $n) = @ARGV; my ($r, $c) = order($s, $n);
  print $s eq 'N3' ? "Below are 12 small drawn marks" : "Below are 12 labels", " and 12 short melodic figures. A singer is holding one note; a figure replaces it briefly, and the singer then returns to the held note. Rate how well each ",
    $s eq 'N3' ? 'mark would picture' : 'label would describe', " each figure, from 0 (not at all) to 10 (perfectly). Judge every pair on its own merits and use the whole range. Do not use any tools, open any files or look anything up: answer from your own judgement only.\n\n";
  print $_ + 1, ". $set{$s}[$r->[$_]]\n" for 0 .. 11; print "\n"; print chr(65 + $_), ". $figure[$c->[$_]]\n" for 0 .. 11;
  print "\nReply with only this JSON: {\"ratings\": [12 lists, one for each numbered item in order, each of 12 numbers for figures A to L], \"recognised\": \"where you think these items come from, if you recognise them, or no\"}\n"; exit }
srand(1);
for my $s (sort keys %set) { my (@m, $judges);
  for my $f (sort glob "doc/accents-names/ratings/$s-*.json") { my ($n) = $f =~ /-(\d+)\.json/; my ($r, $c) = order($s, $n);
    open my $h, '<', $f or die $!; my $j = decode_json(do { local $/; <$h> }); my $q = $j->{ratings}; die "$f: not 12 by 12" if @$q != 12 || grep { @$_ != 12 } @$q;
    my @one; for my $i (0 .. 11) { for my $k (0 .. 11) { $one[$r->[$i]][$c->[$k]] = $q->[$i][$k]; $m[$r->[$i]][$c->[$k]] += $q->[$i][$k] } }
    $judges++; printf "%s judge %d: p %.4f, recognised: %s\n", $s, $n, (score(\@one, [0 .. 11], 100_000))[0], $j->{recognised} }
  next unless $judges; for my $row (@m) { $_ /= $judges for @$row }
  for my $case (['all twelve', 0 .. 11], ['without oleh and iluy', 0 .. 9]) { my ($name, @i) = @$case;
    my ($p, $got, $mean, $best) = score(\@m, \@i, 1_000_000);
    printf "%s %-22s score %.1f, average %.1f, best %.1f: %.0f%% of the way, p %.4f\n", $s, $name, $got, $mean, $best, 100 * ($got - $mean) / ($best - $mean), $p }
  for my $i (0 .. 11) { my @by = sort { $m[$i][$b] <=> $m[$i][$a] } 0 .. 11; my $rank = 1 + grep { $m[$i][$_] > $m[$i][$i] } 0 .. 11;
    printf "  %-11s %-28.28s hers %.1f, ranked %2d; preferred: %s\n", $sign[$i], $set{$s}[$i], $m[$i][$i], $rank, $figure[$by[0]] } }
sub score { my ($m, $i, $times) = @_; my @i = @$i; my $got = sum map { $m->[$_][$_] } @i; my ($hit, $total) = (0, 0); my @p = @i;
  for (1 .. $times) { for (my $k = $#p; $k > 0; $k--) { my $r = int rand($k + 1); @p[$k, $r] = @p[$r, $k] }
    my $t = 0; $t += $m->[$i[$_]][$p[$_]] for 0 .. $#i; $total += $t; $hit++ if $t >= $got - 1e-9 }
  # The best pairing, by dynamic programming over sets of figures.
  my @best = (0) x (1 << @i); for my $set (1 .. $#best) { my $row = -1 + grep { $set >> $_ & 1 } 0 .. $#i;
    $best[$set] = max map { $best[$set & ~(1 << $_)] + $m->[$i[$row]][$i[$_]] } grep { $set >> $_ & 1 } 0 .. $#i }
  return ($hit / $times, $got, $total / $times, $best[-1]) }
