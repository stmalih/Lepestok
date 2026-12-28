FROM python:3.13-alpine
WORKDIR /app
COPY mirror.py .
USER 65534:65534
EXPOSE 8080
CMD ["python", "-B", "mirror.py"]
