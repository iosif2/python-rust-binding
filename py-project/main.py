import netcheck as nc


def main():
    print("Hello from py-project!")
    print("Checking TCP connection to localhost:80")
    print(nc.check_tcp_connection("localhost", 80))
    print("Checking TCP connection to google.com:80")
    print(nc.check_tcp_connection("google.com", 80))
    print("Checking TCP connection to google.com:443")
    print(nc.check_tcp_connection("google.com", 443))


if __name__ == "__main__":
    main()
