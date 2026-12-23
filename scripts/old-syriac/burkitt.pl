#!/usr/bin/env perl
# Put page transcriptions of Burkitt's edition (1904) together, verse by verse.
#   burkitt.pl PAGEDIR > src_texts/OldSyriac/burkitt.tsv
# PAGEDIR holds one file a page, NNN.1, with lines "V<tab>verse<tab>text",
# "CHAPTER<tab>n" and "S<tab>verse<tab>footnote". Verse 0 continues the page before.
# The page gives only verse numbers. The chapter is the one whose Peshitta verse
# shares most words, among the present chapter and later ones; the Peshitta
# supplies nothing else. Doubtful placings go to standard error.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize;
my %nb = (40=>'MAT',41=>'MRK',42=>'LUK',43=>'JHN');
sub cons { my $s = NFD($_[0]); $s =~ tr/אבגדהוזחטיכךלמםנןסעפףצץקרשת/ܐܒܓܕܗܘܙܚܛܝܟܟܠܡܡܢܢܣܥܦܦܨܨܩܪܫܬ/; $s =~ s/[^\x{710}-\x{72C}\s…?]//g; $s }
my (%p, %last); open my $q, '-|:encoding(UTF-8)', 'sqlite3', '-readonly', '-separator', "\t", 'data/haqor.db', 'select ref,word from nt_word join syriac_word using(word_id) where ref>>16 between 40 and 43 order by ref,ord' or die;
while (<$q>) { chomp; my ($r, $w) = split /\t/; my ($b, $c, $v) = ($r>>16, ($r>>8)&255, $r&255); $p{$b}{$c}{$v}{cons($w)} = 1; $last{$b} = $c if $c > ($last{$b} // 0) }
sub score { my ($b, $c, $v, $t) = @_; my $h = $p{$b}{$c}{$v} or return 0; my @w = grep { length > 1 } split ' ', $t; my $n = grep { $h->{$_} } @w; @w ? $n / @w : 0 }
# read the pages: every verse in order, and the Sinaitic footnotes
my $dir = shift or die "usage\n"; my (@out, @note);
for my $f (sort glob "$dir/*.1") { open my $h, '<', $f or die; my ($pg) = $f =~ /(\d+)\.1$/;
  while (<$h>) { chomp; my ($k, $n, $t) = split /\t/, $_, 3; next unless defined $t; ($n) = $n =~ /(\d+)/; next unless defined $n;
    if ($k eq 'V') { $t = join ' ', split ' ', cons($t); $t =~ s/ \?/?/g; next if $t !~ /\p{Syriac}/;
      if ($n == 0 || @out && $n == $out[-1][0] && $pg ne $out[-1][2]) { $out[-1][1] .= " $t" if @out; $out[-1][3]{$pg} = 1 if @out } else { push @out, [$n, $t, $pg, {$pg => 1}] } }
    elsif ($k eq 'S') { push @note, [$n, NFC($t), $pg] } } }
# place them: the cheapest path through the chapters. The Curetonian sometimes
# changes the order of verses, so a step back within a chapter is allowed, at a cost.
my @ch = map { my $b = $_; map { [$b, $_] } 1..$last{$b} } 40..43; my (@cost, @from);
for my $i (0..$#out) { my ($n, $t) = @{$out[$i]}; for my $j (0..$#ch) { my ($b, $c) = @{$ch[$j]}; next unless $p{$b}{$c}{$n}; my $e = 1 - score($b, $c, $n, $t);
    if (!$i) { $cost[$i][$j] = $e + $j; next } my $m = $out[$i-1][0]; my ($best, $w);
    for my $k (0..$#ch) { defined $cost[$i-1][$k] or next; my $s = $k == $j ? ($n > $m ? 0 : .6) : $k == $j-1 ? ($n <= $m ? .1 : .5) : $k < $j ? .8 : 1.5; my $z = $cost[$i-1][$k] + $s; ($best, $w) = ($z, $k) if !defined $best || $z < $best }
    next unless defined $best; $cost[$i][$j] = $best + $e; $from[$i][$j] = $w } }
my ($j) = sort { $cost[-1][$a] <=> $cost[-1][$b] } grep { defined $cost[-1][$_] } 0..$#ch; my (@at, %pg);
for my $i (reverse 0..$#out) { $at[$i] = $j; $j = $from[$i][$j] if $i }
for my $i (0..$#out) { my ($n, $t, $pg, $all) = @{$out[$i]}; my ($b, $c) = @{$ch[$at[$i]]}; $pg{$_}{$n} = "$nb{$b} $c:$n" for keys %$all; $pg{$_}{0} = "$nb{$b} $c:$n" for grep { $_ ne $pg } keys %$all; my $s = score($b, $c, $n, $t); my $d = $i ? $at[$i] - $at[$i-1] : 0;
  warn sprintf "p%s %s %d:%d shares %.2f%s\n", $pg, $nb{$b}, $c, $n, $s, $d < 0 || $d > 1 || !$d && $i && $n <= $out[$i-1][0] ? ' out of order' : '' if $s < .25 || $d < 0 || $d > 1 || !$d && $i && $n <= $out[$i-1][0] }
my %n; for (@note) { my ($n, $t, $pg) = @$_; my $r = $pg{$pg}{$n}; defined $r ? push(@{$n{$r}}, $t) : warn "p$pg note on verse $n not placed\n" }
print "# ref\ttext\tSinaitic, from the footnotes\tpage of the scan\n";
for my $i (0..$#out) { my ($n, $t, $pg) = @{$out[$i]}; my ($b, $c) = @{$ch[$at[$i]]}; my $r = "$nb{$b} $c:$n"; print join("\t", $r, $t, join(' | ', @{delete $n{$r} || []}), $pg), "\n" }
