# The reverse test on the Old Syriac gospels: see doc/nt-original-language/evidence/old-syriac-test.md
# usage: perl scripts/nt-old-syriac.pl NPACKET NKEY OSYR WORKDIR
# NPACKET and NKEY are the whole-NT packet and key (nt-ot-control.pl ... nt), OSYR a
# file of verses: ref, text (burkitt.tsv). The Greek side and the hidden Theodotion verses are
# taken unchanged from the packet; only the gospels' Syriac is replaced.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util 'shuffle';
my ($P, $K, $O, $W) = @ARGV; die "usage\n" unless $W;
my %syr; @syr{split //, 'ܐܒܓܕܗܘܙܚܛܝܟܠܡܢܣܥܦܨܩܪܫܬ'} = split //, 'אבגדהוזחטיכלמנסעפצקרשת';
sub heb { my $s = join '', map { $syr{$_} // $_ } split //, NFD($_[0]); $s =~ s/[^א-ת…]//g; $s }
my %nb = (MAT=>'Matt', MRK=>'Mark', LUK=>'Luke', JHN=>'John'); my (%os, %key, %pk);
open my $o, '<', $O or die; while (<$o>) { next if /^#/; chomp; my ($r, $t) = split /\t/; $r =~ s/^(\w+)/$nb{$1}/ or die $r; $os{$r} = defined $os{$r} ? "$os{$r} $t" : $t }
open my $k, '<', $K or die; while (<$k>) { chomp; my ($i, $s, $r) = split /\t/; $key{$i} = [$s, $r] }
open my $p, '<', $P or die; while (<$p>) { chomp; my ($i, $g, $s) = split /\t/; $pk{$i} = [$g, $s] }
# proper names: Syriac forms the first packet hid, found by comparing it with the Peshitta itself
my %name; { my %full; open my $q, '-|:encoding(UTF-8)', 'sqlite3', '-readonly', '-separator', "\t", 'data/haqor.db', 'select ref,word from nt_word join syriac_word using(word_id) where ref>>16 between 40 and 43 order by ref,ord' or die;
  my %b = (40=>'Matt', 41=>'Mark', 42=>'Luke', 43=>'John'); while (<$q>) { chomp; my ($r, $w) = split /\t/; my $h = heb($w); push @{$full{$b{$r>>16} . ' ' . (($r>>8)&255) . ':' . ($r&255)}}, $h if $h ne '' }
  my (%y, %n); for my $i (keys %key) { my $f = $full{$key{$i}[1]} or next; my @m = split ' ', $pk{$i}[1]; next if @m != @$f; for (0..$#m) { $m[$_] eq '[name]' ? $y{$f->[$_]}++ : $n{$f->[$_]}++ } } $name{$_} = 1 for grep { $y{$_} > ($n{$_} // 0) } keys %y }
my $isname = sub { my $w = shift; for (0..3) { return 1 if $name{$w}; last unless $w =~ s/^[ודבל]// && length $w > 2 } 0 };
my (@d, %c); for my $i (sort keys %key) { my ($s, $r) = @{$key{$i}};
  if ($s =~ /Theodotion/) { push @d, [$s, $r, @{$pk{$i}}]; next } next unless $s eq 'NT gospels';
  my $t = $os{$r} or do { $c{absent}++; next }; my @w = map { $isname->($_) ? '[name]' : $_ } grep { $_ ne '' } map { heb($_) } split ' ', $t;
  my $x = @w / (split ' ', $pk{$i}[0]); if ($x > 1.6 || $x < .35) { $c{length}++; next } $c{read}++; push @d, ['Old Syriac', $r, $pk{$i}[0], "@w"] }
srand(97); my $n = 0; open my $a, '>', "$W/O.packet.tsv" or die; open my $z, '>', "$W/O.key.tsv" or die;
for (shuffle @d) { $n++; print $a join("\t", "O$n", @$_[2, 3]), "\n"; print $z join("\t", "O$n", @$_[0, 1]), "\n" } print "packet: $n items; ", join(', ', map { "$_ $c{$_}" } sort keys %c), "\n";
