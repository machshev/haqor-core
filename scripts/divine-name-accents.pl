#!/usr/bin/env perl
# Write the accents the import drops from the divine name (ADR 5), for
# haqor_core::chant. Run from the repository root:
#   perl scripts/divine-name-accents.pl > crates/haqor-core/src/divine_name_accents.txt
#
# One line a chapter: book.chapter, then each verse with the name as
# verse:marks, one group of marks per occurrence separated by commas. Marks are
# the low byte of each code point in hex; those before a slash stand on the yod.
use strict; use warnings; use utf8; use Unicode::Normalize;
my @books = qw(Genesis Exodus Leviticus Numbers Deuteronomy Joshua Judges Samuel_1 Samuel_2 Kings_1 Kings_2
  Isaiah Jeremiah Ezekiel Hosea Joel Amos Obadiah Jonah Micah Nahum Habakkuk Zephaniah Haggai Zechariah Malachi
  Psalms Proverbs Job Song_of_Songs Ruth Lamentations Ecclesiastes Esther Daniel Ezra Nehemiah Chronicles_1 Chronicles_2);
my $M = qr/[^\x{05D0}-\x{05EA}]*/;
for my $n (0 .. $#books) {
  open my $h, '<:utf8', "src_texts/UXLC/Books/$books[$n].xml" or die "$books[$n]: $!";
  my $x = do { local $/; <$h> };
  while ($x =~ m{<c n="(\d+)">(.*?)</c>}sg) { my ($c, $body) = ($1, $2); my @out;
    while ($body =~ m{<v n="(\d+)">(.*?)</v>}sg) { my ($v, $t) = ($1, $2); my @names;
      while ($t =~ m{<(w|q)>(.*?)</\1>}sg) { my $w = $2; $w =~ s{<x>.*?</x>}{}sg; $w =~ s/<[^>]+>//g; $w = NFD($w);
        next unless $w =~ /^(?:[\x{05D5}\x{05DC}\x{05D1}\x{05DB}\x{05DE}\x{05D4}\x{05E9}]$M){0,2}\x{05D9}($M)(\x{05D4}$M\x{05D5}$M\x{05D4}$M)$/;
        my @m = map { my $s = $_; join '', map { sprintf '%02X', ord($_) & 0xFF } $s =~ /[\x{0591}-\x{05AE}\x{05BD}]/g } $1, $2;
        push @names, $m[0] eq '' ? $m[1] : "$m[0]/$m[1]" }
      push @out, "$v:" . join(',', @names) if @names }
    print $n + 1, ".$c ", join(' ', @out), "\n" if @out } }
