<?php
declare(strict_types=1);

// Child of loader.php: prints the version of the C library, or the error of the loader.
require __DIR__ . '/autoload.php';

use RiceMath\Dynamics\Dynamics;
use RiceMath\Dynamics\DynamicsException;

try {
    $version = Dynamics::version();
    echo 'version ', $version, "\n";
} catch (DynamicsException $e) {
    echo $e->kind->name, ' ', $e->getMessage(), "\n";
    exit(3);
}
