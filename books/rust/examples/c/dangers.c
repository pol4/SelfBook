/* Примеры на C из главы 2 «Хроника падений».
 *
 * Сборка (только для демонстрации; часть кода намеренно уязвима!):
 *     gcc -O0 -o overflow overflow.c   # соберите и запустите ОСТОРОЖНО
 *
 * Эти файлы не входят в cargo-проект: они показывают, как выглядят
 * ошибки памяти в C, которым Rust противопоставляет свою модель.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* 2.1. Переполнение буфера: функция не знает длину dst. */
void copy_name(char *dst, char *src) {
    int i = 0;
    while (src[i] != '\0') {   /* копируем, пока не ноль-терминатор */
        dst[i] = src[i];
        i++;
    }
    dst[i] = '\0';
}

/* 2.3. Use-after-free: указатель переживает освобождение. */
void use_after_free(void) {
    char *p = malloc(64);
    free(p);                 /* память возвращена аллокатору */
    printf("%s\n", p);       /* обращение к освобождённой памяти */
}

int main(void) {
    /* Демонстрация переполнения (НЕ запускайте на продакшене!).
     * Обратите внимание: dst выделен всего на 8 байт, а строка длиннее. */
    char small[8];
    copy_name(small, "this string is much longer than eight bytes");
    printf("%s\n", small);
    return 0;
}
