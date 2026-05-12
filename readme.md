# Tutorial 8 - Understanding Publisher and Message Broker

## Link commit gambar
https://drive.google.com/drive/folders/1beGB2Wqq6JWSt3mrYyfPMhI2buMBMf8B?usp=sharing

## Jawaban Pertanyaan

### a. Berapa banyak data yang dikirim oleh program publisher dalam satu kali jalan?
Berdasarkan kode pada fungsi `main()`, program publisher akan mengirimkan **5 buah pesan** (data) ke message broker. Hal ini terlihat dari pemanggilan metode `p.publish_event` yang dilakukan sebanyak lima kali untuk mengirimkan objek `UserCreatedEventMessage` dengan `user_id` dari "1" sampai dengan "5".

### b. Apa artinya URL "amqp://guest:guest@localhost:5672" sama dengan yang ada di program subscriber?
Artinya, kedua program tersebut (Publisher dan Subscriber) menggunakan **titik akhir (endpoint) yang sama** untuk berkomunikasi dengan Message Broker. 
* **Publisher** bertindak sebagai pengirim pesan ke broker di alamat tersebut.
* **Subscriber** bertindak sebagai penerima (pendengar) pesan dari broker di alamat yang sama.
Keduanya harus terhubung ke host, port, dan menggunakan kredensial yang sama agar pesan yang dikirim oleh Publisher dapat diterima oleh Subscriber melalui perantara RabbitMQ.

---

### how the spike got to do with running the publisher.
Munculnya lonjakan atau spike pada grafik dashboard RabbitMQ terjadi karena adanya aktivitas pengiriman pesan yang masuk ke sistem secara mendadak saat program publisher dijalankan. Ketika kamu mengeksekusi kode tersebut, publisher akan mengirimkan lima buah pesan sekaligus dalam waktu yang sangat singkat, sehingga grafik Message Rate akan langsung naik secara vertikal untuk mencerminkan volume data yang diterima oleh broker.

Jika program subscriber tidak sedang aktif, pesan-pesan ini akan ditampung terlebih dahulu di dalam antrean, yang kemudian menyebabkan grafik Queued Messages menunjukkan angka yang lebih tinggi. Lonjakan ini pada dasarnya adalah representasi visual dari beban kerja sesaat yang diproses oleh RabbitMQ dalam menerima, memvalidasi, dan menyimpan pesan-pesan tersebut di memori sebelum nantinya diambil oleh subscriber.

### You see the spike of the message queue is reduced quicker than before. why it is like that
#### Mengapa jumlah antrean (queue) bisa menumpuk?
Saat kita menambahkan thread::sleep(ten_millis), kita mensimulasikan proses komputasi yang berat (seperti saat "SIAK War"). Karena publisher mengirim pesan jauh lebih cepat daripada kemampuan subscriber untuk memprosesnya (1 detik per pesan), terjadi penumpukan pesan di dalam antrean RabbitMQ. Jumlah total antrean (misalnya 20 atau lebih) adalah akumulasi dari pesan-pesan yang sudah dikirim oleh publisher tetapi masih "mengantre" menunggu giliran untuk diproses oleh subscriber yang lambat tersebut.

#### Mengapa menggunakan tiga subscriber membuat antrean lebih cepat habis?
Dengan menjalankan tiga konsol subscriber sekaligus, kita menerapkan konsep Horizontal Scaling. RabbitMQ akan membagi beban pesan secara merata (Round Robin) ke semua subscriber yang terhubung ke queue yang sama. Meskipun setiap individu subscriber tetap lambat (tetap ada delay 1 detik), secara kolektif mereka mampu memproses tiga pesan secara bersamaan dalam satu waktu. Hal ini menyebabkan grafik lonjakan pesan pada RabbitMQ menurun lebih cepat dibandingkan jika hanya ada satu subscriber yang bekerja sendirian.

#### Apa yang bisa ditingkatkan?
Setelah melihat cara kerja publisher dan subscriber, ada beberapa hal yang bisa ditingkatkan:

- Error Handling: Kode saat ini masih menggunakan unwrap(). Dalam sistem produksi, sebaiknya kita menggunakan penanganan error yang lebih baik agar program tidak langsung crash jika koneksi ke RabbitMQ terputus.

- Concurrency di sisi Subscriber: Selain menambah jumlah terminal (proses), kita juga bisa menggunakan fitur multithreading atau async di dalam satu program subscriber agar bisa memproses lebih dari satu pesan sekaligus tanpa harus membuka banyak terminal.

- Acknowledge Management: Kita perlu memastikan bahwa pesan benar-benar sudah sukses diproses sebelum dihapus dari antrean (acknowledgment), agar jika salah satu subscriber mati saat memproses pesan, pesan tersebut tidak hilang dan bisa dilempar ke subscriber lain yang masih hidup.
