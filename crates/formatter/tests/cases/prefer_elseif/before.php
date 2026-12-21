<?php

if ($a) {
    a();
} else if ($b) {
    b();
} elseif ($c) {
    c();
} else if ($d) {
    d();
} else {
    e();
}

if ($a) {
    a();
} else /* keep */ if ($b) {
    b();
}

if ($a) {
    a();
} else if ($b):
    b();
endif;

if ($a)
    a();
else if ($b)
    b();
else
    c();

if ($a)
    a();
else if ($b) // Comment
    b();
else
    c();
