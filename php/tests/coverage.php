<?php
declare(strict_types=1);

// Every function of the C headers needs a call in the package or a line in not-in-this-package.tsv.
require __DIR__ . '/autoload.php';

/**
 * Return the faults of the coverage.
 *
 * @param list<string> $names
 * @param array<string, string> $listed
 * @return list<string>
 */
function coverageFaults(array $names, string $source, array $listed): array
{
    $faults = $names === [] ? ['no function name was found in the C headers'] : [];
    foreach ($names as $name) {
        $called = str_contains($source, '->' . $name . '(');
        if (!$called && !isset($listed[$name])) {
            $faults[] = "{$name}: no call in php/src and no line in php/not-in-this-package.tsv";
        }
        if ($called && isset($listed[$name])) {
            $faults[] = "{$name}: has a call, so remove its line of php/not-in-this-package.tsv";
        }
    }
    foreach (array_keys($listed) as $name) {
        if (!in_array($name, $names, true)) {
            $faults[] = "{$name}: in php/not-in-this-package.tsv but not in the C headers";
        }
        if (trim($listed[$name]) === '') {
            $faults[] = "{$name}: no reason in php/not-in-this-package.tsv";
        }
    }
    return $faults;
}

$names = headerFunctions();
$source = packageSource();
$listed = notInThisPackage();
$faults = coverageFaults($names, $source, $listed);
check($faults === [], "coverage:\n  " . implode("\n  ", $faults));

// The check must fail, and name the function, for a function that has no wrapper and no reason.
$fake = 'rm_dynamics_fake_bulk_call';
$bad = coverageFaults([...$names, $fake], $source, $listed);
check(count($bad) === 1 && str_contains($bad[0], $fake), 'a missing wrapper is not named');
check(coverageFaults([], $source, $listed) !== [], 'an empty header list does not fail');

printf("coverage ok: %d C functions, %d not in this package\n", count($names), count($listed));
